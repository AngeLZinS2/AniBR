#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
RELEASE_DIR="${APP_DIR}/release"

INSTALL_DEPS=false
CHECK_ONLY=false
BUNDLES="rpm,appimage"

DNF_PACKAGES=(
  webkit2gtk4.1-devel
  openssl-devel
  curl
  wget
  file
  libappindicator-gtk3-devel
  librsvg2-devel
  gtk3-devel
  patchelf
  rpm-build
  pkgconf-pkg-config
  gstreamer1-devel
  gstreamer1-plugins-base-devel
  gcc
  gcc-c++
  make
)

usage() {
  cat <<'EOF'
AniBR | Build nativo para Fedora (.rpm + .AppImage)

Uso:
  ./packaging/build-fedora.sh [opções]

Opções:
  --install-deps        Instala automaticamente dependências via dnf
  --bundles <lista>     Bundles Tauri a gerar (padrão: rpm,appimage)
  --check-only          Apenas verifica dependências sem compilar
  -h, --help            Exibe esta ajuda
EOF
}

log() {
  printf '[build-fedora] %s\n' "$*"
}

err() {
  printf '[build-fedora] ERRO: %s\n' "$*" >&2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --install-deps)
      INSTALL_DEPS=true
      shift
      ;;
    --bundles)
      if [[ $# -lt 2 ]]; then
        err "O parâmetro --bundles requer um valor (ex.: rpm,appimage)."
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
  err "Este script deve ser executado em Linux (Fedora e derivados baseados em DNF)."
  exit 1
fi

if ! command -v rpm >/dev/null 2>&1 || ! command -v dnf >/dev/null 2>&1; then
  err "dnf/rpm não encontrado. Este script é destinado ao Fedora e derivados."
  exit 1
fi

check_or_install_dnf_deps() {
  local missing=()
  local pkg
  for pkg in "${DNF_PACKAGES[@]}"; do
    if ! rpm -q "${pkg}" >/dev/null 2>&1; then
      missing+=("${pkg}")
    fi
  done

  if [[ ${#missing[@]} -eq 0 ]]; then
    log "Todas as dependências de sistema (dnf) estão instaladas."
    return 0
  fi

  if [[ "${INSTALL_DEPS}" == "true" ]]; then
    log "Instalando dependências ausentes via dnf: ${missing[*]}"
    sudo dnf install -y "${missing[@]}"
  else
    err "Dependências dnf ausentes: ${missing[*]}"
    printf '\nInstale com:\n  sudo dnf install -y %s\n' "${missing[*]}" >&2
    printf 'Ou execute novamente com: ./packaging/build-fedora.sh --install-deps\n' >&2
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

Instale Node.js 20+:
  sudo dnf install -y nodejs npm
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

check_or_install_dnf_deps
check_toolchain

if [[ "${CHECK_ONLY}" == "true" ]]; then
  log "Verificação concluída com sucesso (--check-only)."
  exit 0
fi

install_npm_deps

cd "${APP_DIR}"
# Evita falhas de FUSE e strip (.relr.dyn) do linuxdeploy em versões recentes do Fedora
export APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}"
export NO_STRIP="${NO_STRIP:-true}"

log "Iniciando build Tauri v2 (bundles: ${BUNDLES})..."
npx tauri build --bundles "${BUNDLES}"

mkdir -p "${RELEASE_DIR}"
BUNDLE_ROOT="${APP_DIR}/src-tauri/target/release/bundle"
COPIED=0

if [[ -d "${BUNDLE_ROOT}/rpm" ]]; then
  while IFS= read -r -d '' artifact; do
    cp -f "${artifact}" "${RELEASE_DIR}/"
    log "Copiado: ${RELEASE_DIR}/$(basename "${artifact}")"
    COPIED=$((COPIED + 1))
  done < <(find "${BUNDLE_ROOT}/rpm" -maxdepth 1 -type f -name '*.rpm' -print0)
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
  err "Nenhum artefato .rpm ou .AppImage foi encontrado em ${BUNDLE_ROOT}."
  exit 1
fi

log "Build concluído com sucesso! ${COPIED} artefato(s) disponível(is) em: ${RELEASE_DIR}"
