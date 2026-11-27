#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
ARCH_PKG_DIR="${SCRIPT_DIR}/arch"
RELEASE_DIR="${APP_DIR}/release"

INSTALL_DEPS=false
INSTALL_PKG=false
CHECK_ONLY=false
BUILD_PKG=true
BUILD_APPIMAGE=false

PACMAN_PACKAGES=(
  base-devel
  webkit2gtk-4.1
  gtk3
  libayatana-appindicator
  librsvg
  openssl
  gst-plugins-base
  gst-plugins-good
  nodejs
  npm
  pkgconf
  patchelf
  git
)

usage() {
  cat <<'EOF'
AniBR | Build nativo para Arch Linux (.pkg.tar.zst + opcional .AppImage)

Uso:
  ./packaging/build-arch.sh [opções]

Opções:
  --install-deps        Instala dependências ausentes via pacman
  --install             Instala o pacote gerado via makepkg -i
  --with-appimage       Compila também o bundle .AppImage além do .pkg.tar.zst
  --appimage-only       Compila apenas o bundle .AppImage via Tauri v2
  --check-only          Apenas verifica dependências sem compilar
  -h, --help            Exibe esta ajuda
EOF
}

log() {
  printf '[build-arch] %s\n' "$*"
}

err() {
  printf '[build-arch] ERRO: %s\n' "$*" >&2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --install-deps)
      INSTALL_DEPS=true
      shift
      ;;
    --install)
      INSTALL_PKG=true
      shift
      ;;
    --with-appimage)
      BUILD_APPIMAGE=true
      shift
      ;;
    --appimage-only)
      BUILD_PKG=false
      BUILD_APPIMAGE=true
      shift
      ;;
    --check-only)
      CHECK_ONLY=true
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      err "Opção desconhecida: $1"
      usage
      exit 1
      ;;
  esac
done

if [[ "$(uname -s)" != "Linux" ]]; then
  err "Este script deve ser executado em Arch Linux ou derivados (Manjaro, EndeavourOS, CachyOS)."
  exit 1
fi

if ! command -v pacman >/dev/null 2>&1; then
  err "pacman não encontrado. Este script é destinado a Arch Linux e derivados."
  exit 1
fi

if [[ "${BUILD_PKG}" == "true" && "$(id -u)" -eq 0 ]]; then
  err "makepkg não pode ser executado como root. Execute com um usuário comum."
  exit 1
fi

check_or_install_pacman_deps() {
  local missing=()
  local pkg
  for pkg in "${PACMAN_PACKAGES[@]}"; do
    if ! pacman -Qi "${pkg}" >/dev/null 2>&1 && ! pacman -Qg "${pkg}" >/dev/null 2>&1; then
      missing+=("${pkg}")
    fi
  done

  if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
    missing+=("rust")
  fi

  if [[ ${#missing[@]} -eq 0 ]]; then
    log "Todas as dependências de sistema (pacman) estão instaladas."
    return 0
  fi

  if [[ "${INSTALL_DEPS}" == "true" ]]; then
    log "Instalando dependências ausentes via pacman: ${missing[*]}"
    sudo pacman -S --needed --noconfirm "${missing[@]}"
  else
    err "Dependências pacman ausentes: ${missing[*]}"
    printf '\nInstale com:\n  sudo pacman -S --needed %s\n' "${missing[*]}" >&2
    printf 'Ou execute novamente com: ./packaging/build-arch.sh --install-deps\n' >&2
    exit 1
  fi
}

check_toolchain() {
  local missing_tools=()
  command -v node >/dev/null 2>&1 || missing_tools+=("node (>= 20)")
  command -v npm >/dev/null 2>&1 || missing_tools+=("npm")
  command -v rustc >/dev/null 2>&1 || missing_tools+=("rustc")
  command -v cargo >/dev/null 2>&1 || missing_tools+=("cargo")
  if [[ "${BUILD_PKG}" == "true" ]]; then
    command -v makepkg >/dev/null 2>&1 || missing_tools+=("makepkg (base-devel)")
  fi

  if [[ ${#missing_tools[@]} -gt 0 ]]; then
    err "Ferramentas de build ausentes: ${missing_tools[*]}"
    exit 1
  fi

  local node_major
  node_major="$(node -p 'process.versions.node.split(".")[0]')"
  if [[ "${node_major}" -lt 20 ]]; then
    err "Node.js >= 20 é recomendado (encontrado: $(node -v))."
    exit 1
  fi

  log "Toolchain verificada: node $(node -v), npm $(npm -v), $(rustc --version)"
}

check_or_install_pacman_deps
check_toolchain

if [[ "${CHECK_ONLY}" == "true" ]]; then
  log "Verificação concluída com sucesso (--check-only)."
  exit 0
fi

mkdir -p "${RELEASE_DIR}"
COPIED=0

if [[ "${BUILD_PKG}" == "true" ]]; then
  TMP_WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/anibr-arch-pkg.XXXXXX")"
  cleanup() {
    rm -rf "${TMP_WORK_DIR}"
  }
  trap cleanup EXIT

  cp -f "${ARCH_PKG_DIR}/PKGBUILD" "${TMP_WORK_DIR}/PKGBUILD"
  cp -f "${ARCH_PKG_DIR}/anibr-cinema-os.desktop" "${TMP_WORK_DIR}/anibr-cinema-os.desktop"

  MAKEPKG_FLAGS=(-f --noconfirm)
  if [[ "${INSTALL_PKG}" == "true" ]]; then
    MAKEPKG_FLAGS+=(-i)
  fi

  log "Compilando pacote nativo Arch Linux via makepkg..."
  (
    cd "${TMP_WORK_DIR}"
    ANIBR_SRC_DIR="${APP_DIR}" makepkg "${MAKEPKG_FLAGS[@]}"
  )

  while IFS= read -r -d '' artifact; do
    cp -f "${artifact}" "${RELEASE_DIR}/"
    log "Copiado: ${RELEASE_DIR}/$(basename "${artifact}")"
    COPIED=$((COPIED + 1))
  done < <(find "${TMP_WORK_DIR}" -maxdepth 1 -type f -name '*.pkg.tar.*' -print0)
fi

if [[ "${BUILD_APPIMAGE}" == "true" ]]; then
  cd "${APP_DIR}"
  log "Instalando dependências npm para build AppImage..."
  if [[ -f package-lock.json ]]; then
    npm ci --no-audit --no-fund
  else
    npm install --no-audit --no-fund
  fi
  if [[ -f frontend/package-lock.json ]]; then
    npm --prefix frontend ci --no-audit --no-fund
  else
    npm --prefix frontend install --no-audit --no-fund
  fi

  export APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}"
  export NO_STRIP="${NO_STRIP:-true}"

  log "Iniciando build Tauri v2 (.AppImage)..."
  npx tauri build --bundles appimage

  BUNDLE_ROOT="${APP_DIR}/src-tauri/target/release/bundle"
  if [[ -d "${BUNDLE_ROOT}/appimage" ]]; then
    while IFS= read -r -d '' artifact; do
      cp -f "${artifact}" "${RELEASE_DIR}/"
      chmod +x "${RELEASE_DIR}/$(basename "${artifact}")"
      log "Copiado: ${RELEASE_DIR}/$(basename "${artifact}")"
      COPIED=$((COPIED + 1))
    done < <(find "${BUNDLE_ROOT}/appimage" -maxdepth 1 -type f -name '*.AppImage' -print0)
  fi
fi

if [[ ${COPIED} -eq 0 ]]; then
  err "Nenhum artefato (.pkg.tar.* ou .AppImage) foi produzido."
  exit 1
fi

log "Build concluído com sucesso! ${COPIED} artefato(s) disponível(is) em: ${RELEASE_DIR}"
