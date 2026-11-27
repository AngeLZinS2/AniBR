#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
RELEASE_DIR="${APP_DIR}/release"

INSTALL_DEPS=false
CHECK_ONLY=false
BUNDLES="deb,appimage"

APT_PACKAGES=(
  build-essential
  curl
  wget
  file
  libxdo-dev
  libssl-dev
  libayatana-appindicator3-dev
  librsvg2-dev
  libwebkit2gtk-4.1-dev
  libgtk-3-dev
  patchelf
  pkg-config
  libgstreamer1.0-dev
  libgstreamer-plugins-base1.0-dev
)

usage() {
  cat <<'EOF'
AniBR | Build nativo para Debian / Ubuntu (.deb + .AppImage)

Uso:
  ./packaging/build-debian.sh [opções]

Opções:
  --install-deps        Instala automaticamente dependências via apt-get
  --bundles <lista>     Bundles Tauri a gerar (padrão: deb,appimage)
  --check-only          Apenas verifica dependências sem compilar
  -h, --help            Exibe esta ajuda
EOF
}

log() {
  printf '[build-debian] %s\n' "$*"
}

err() {
  printf '[build-debian] ERRO: %s\n' "$*" >&2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --install-deps)
      INSTALL_DEPS=true
      shift
      ;;
    --bundles)
      if [[ $# -lt 2 ]]; then
        err "O parâmetro --bundles requer um valor (ex.: deb,appimage)."
        exit 1
      fi
      BUNDLES="$2"
      shift 2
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
  err "Este script deve ser executado em Linux (Debian/Ubuntu e derivados)."
  exit 1
fi

if ! command -v dpkg-query >/dev/null 2>&1 || ! command -v apt-get >/dev/null 2>&1; then
  err "apt-get/dpkg não encontrado. Este script é destinado a Debian, Ubuntu, Linux Mint e Pop!_OS."
  exit 1
fi

check_or_install_apt_deps() {
  local missing=()
  local pkg
  for pkg in "${APT_PACKAGES[@]}"; do
    if ! dpkg-query -W -f='${Status}' "${pkg}" 2>/dev/null | grep -q "install ok installed"; then
      missing+=("${pkg}")
    fi
  done

  if [[ ${#missing[@]} -eq 0 ]]; then
    log "Todas as dependências de sistema (apt) estão instaladas."
    return 0
  fi

  if [[ "${INSTALL_DEPS}" == "true" ]]; then
    log "Instalando dependências ausentes via apt-get: ${missing[*]}"
    sudo apt-get update
    sudo apt-get install -y "${missing[@]}"
  else
    err "Dependências apt ausentes: ${missing[*]}"
    printf '\nInstale com:\n  sudo apt-get update && sudo apt-get install -y %s\n' "${missing[*]}" >&2
    printf 'Ou execute novamente com: ./packaging/build-debian.sh --install-deps\n' >&2
    exit 1
  fi
}

check_toolchain() {
  local missing_tools=()
  command -v node >/dev/null 2>&1 || missing_tools+=("node (>= 20)")
  command -v npm >/dev/null 2>&1 || missing_tools+=("npm")
  command -v rustc >/dev/null 2>&1 || missing_tools+=("rustc")
  command -v cargo >/dev/null 2>&1 || missing_tools+=("cargo")

  if [[ ${#missing_tools[@]} -gt 0 ]]; then
    err "Ferramentas de build ausentes: ${missing_tools[*]}"
    cat >&2 <<'EOF'

Instale Rust via rustup:
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

Instale Node.js 20 LTS (NodeSource ou nvm):
  https://nodejs.org/
EOF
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

install_npm_deps() {
  cd "${APP_DIR}"
  log "Instalando dependências npm do projeto Tauri..."
  if [[ -f package-lock.json ]]; then
    npm ci --no-audit --no-fund
  else
    npm install --no-audit --no-fund
  fi

  log "Instalando dependências npm do frontend..."
  if [[ -f frontend/package-lock.json ]]; then
    npm --prefix frontend ci --no-audit --no-fund
  else
    npm --prefix frontend install --no-audit --no-fund
  fi
}

check_or_install_apt_deps
check_toolchain

if [[ "${CHECK_ONLY}" == "true" ]]; then
  log "Verificação concluída com sucesso (--check-only)."
  exit 0
fi

install_npm_deps

cd "${APP_DIR}"
export APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}"

log "Iniciando build Tauri v2 (bundles: ${BUNDLES})..."
npx tauri build --bundles "${BUNDLES}"

mkdir -p "${RELEASE_DIR}"
BUNDLE_ROOT="${APP_DIR}/src-tauri/target/release/bundle"
COPIED=0

if [[ -d "${BUNDLE_ROOT}/deb" ]]; then
  while IFS= read -r -d '' artifact; do
    cp -f "${artifact}" "${RELEASE_DIR}/"
    log "Copiado: ${RELEASE_DIR}/$(basename "${artifact}")"
    COPIED=$((COPIED + 1))
  done < <(find "${BUNDLE_ROOT}/deb" -maxdepth 1 -type f -name '*.deb' -print0)
fi

if [[ -d "${BUNDLE_ROOT}/appimage" ]]; then
  while IFS= read -r -d '' artifact; do
    cp -f "${artifact}" "${RELEASE_DIR}/"
    chmod +x "${RELEASE_DIR}/$(basename "${artifact}")"
    log "Copiado: ${RELEASE_DIR}/$(basename "${artifact}")"
    COPIED=$((COPIED + 1))
  done < <(find "${BUNDLE_ROOT}/appimage" -maxdepth 1 -type f -name '*.AppImage' -print0)
fi

if [[ ${COPIED} -eq 0 ]]; then
  err "Nenhum artefato .deb ou .AppImage foi encontrado em ${BUNDLE_ROOT}."
  exit 1
fi

log "Build concluído com sucesso! ${COPIED} artefato(s) disponível(is) em: ${RELEASE_DIR}"
