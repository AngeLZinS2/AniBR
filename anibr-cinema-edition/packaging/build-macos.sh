#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
RELEASE_DIR="${APP_DIR}/release"

TARGET_ARG="native"
BUNDLES="dmg,app"
ADHOC_SIGN=false
INSTALL_DEPS=false
CHECK_ONLY=false

usage() {
  cat <<'EOF'
AniBR | Build nativo para macOS (.dmg + .app)

Uso:
  ./packaging/build-macos.sh [opções]

Opções:
  --target <alvo>       Alvo de arquitetura:
                          native (padrão, detecta Apple Silicon ou Intel)
                          apple-silicon | arm64 | aarch64-apple-darwin
                          intel | x64 | x86_64-apple-darwin
                          universal | universal-apple-darwin
  --bundles <lista>     Bundles Tauri a gerar (padrão: dmg,app)
  --adhoc-sign          Aplica assinatura ad-hoc (codesign --sign -) no .app local
  --install-deps        Adiciona os targets Rust necessários via rustup
  --check-only          Apenas verifica dependências sem compilar
  -h, --help            Exibe esta ajuda
EOF
}

log() {
  printf '[build-macos] %s\n' "$*"
}

err() {
  printf '[build-macos] ERRO: %s\n' "$*" >&2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      if [[ $# -lt 2 ]]; then
        err "O parâmetro --target requer um valor."
        exit 1
      fi
      TARGET_ARG="$2"
      shift 2
      ;;
    --bundles)
      if [[ $# -lt 2 ]]; then
        err "O parâmetro --bundles requer um valor (ex.: dmg,app)."
        exit 1
      fi
      BUNDLES="$2"
      shift 2
      ;;
    --adhoc-sign)
      ADHOC_SIGN=true
      shift
      ;;
    --install-deps)
      INSTALL_DEPS=true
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

if [[ "$(uname -s)" != "Darwin" ]]; then
  err "Este script deve ser executado em macOS."
  exit 1
fi

resolve_target() {
  case "${TARGET_ARG}" in
    native)
      if [[ "$(uname -m)" == "arm64" ]]; then
        RUST_TARGET="aarch64-apple-darwin"
        ARCH_LABEL="apple-silicon"
        REQUIRED_TARGETS=("aarch64-apple-darwin")
      else
        RUST_TARGET="x86_64-apple-darwin"
        ARCH_LABEL="intel"
        REQUIRED_TARGETS=("x86_64-apple-darwin")
      fi
      ;;
    apple-silicon|arm64|aarch64-apple-darwin)
      RUST_TARGET="aarch64-apple-darwin"
      ARCH_LABEL="apple-silicon"
      REQUIRED_TARGETS=("aarch64-apple-darwin")
      ;;
    intel|x64|x86_64-apple-darwin)
      RUST_TARGET="x86_64-apple-darwin"
      ARCH_LABEL="intel"
      REQUIRED_TARGETS=("x86_64-apple-darwin")
      ;;
    universal|universal-apple-darwin)
      RUST_TARGET="universal-apple-darwin"
      ARCH_LABEL="universal"
      REQUIRED_TARGETS=("aarch64-apple-darwin" "x86_64-apple-darwin")
      ;;
    *)
      err "Alvo inválido: ${TARGET_ARG}"
      usage
      exit 1
      ;;
  esac
}

check_toolchain() {
  if ! xcode-select -p >/dev/null 2>&1; then
    err "Xcode Command Line Tools não encontrado. Instale com: xcode-select --install"
    exit 1
  fi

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

Instale Node.js 20+ via Homebrew:
  brew install node@20
EOF
    exit 1
  fi

  local node_major
  node_major="$(node -p 'process.versions.node.split(".")[0]')"
  if [[ "${node_major}" -lt 20 ]]; then
    err "Node.js >= 20 é recomendado (encontrado: $(node -v))."
    exit 1
  fi

  if command -v rustup >/dev/null 2>&1; then
    local installed_targets
    installed_targets="$(rustup target list --installed)"
    local t
    for t in "${REQUIRED_TARGETS[@]}"; do
      if ! printf '%s\n' "${installed_targets}" | grep -qx "${t}"; then
        if [[ "${INSTALL_DEPS}" == "true" ]]; then
          log "Adicionando target Rust ${t} via rustup..."
          rustup target add "${t}"
        else
          err "Target Rust '${t}' não instalado."
          printf 'Instale com:\n  rustup target add %s\n' "${t}" >&2
          printf 'Ou execute novamente com: ./packaging/build-macos.sh --target %s --install-deps\n' "${TARGET_ARG}" >&2
          exit 1
        fi
      fi
    done
  else
    log "Aviso: rustup não encontrado; assumindo que o target ${RUST_TARGET} já está disponível."
  fi

  log "Toolchain verificada: node $(node -v), npm $(npm -v), $(rustc --version), target=${RUST_TARGET}"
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

resolve_target
check_toolchain

if [[ "${CHECK_ONLY}" == "true" ]]; then
  log "Verificação concluída com sucesso (--check-only)."
  exit 0
fi

install_npm_deps

cd "${APP_DIR}"
APP_VERSION="$(node -p "require('./package.json').version")"

log "Iniciando build Tauri v2 para macOS (${RUST_TARGET}, bundles: ${BUNDLES})..."
npx tauri build --target "${RUST_TARGET}" --bundles "${BUNDLES}"

mkdir -p "${RELEASE_DIR}"
BUNDLE_ROOT="${APP_DIR}/src-tauri/target/${RUST_TARGET}/release/bundle"
COPIED=0

if [[ -d "${BUNDLE_ROOT}/macos" ]]; then
  while IFS= read -r -d '' app_bundle; do
    if [[ "${ADHOC_SIGN}" == "true" ]]; then
      log "Aplicando assinatura ad-hoc em $(basename "${app_bundle}")..."
      codesign --force --deep --sign - "${app_bundle}"
    fi

    dest_app_tar="${RELEASE_DIR}/AniBR-v${APP_VERSION}-macos-${ARCH_LABEL}.app.tar.gz"
    tar -C "${BUNDLE_ROOT}/macos" -czf "${dest_app_tar}" "$(basename "${app_bundle}")"
    log "Empacotado .app: ${dest_app_tar}"
    COPIED=$((COPIED + 1))
  done < <(find "${BUNDLE_ROOT}/macos" -maxdepth 1 -type d -name '*.app' -print0)
fi

if [[ -d "${BUNDLE_ROOT}/dmg" ]]; then
  while IFS= read -r -d '' dmg_file; do
    dest_dmg="${RELEASE_DIR}/AniBR-v${APP_VERSION}-macos-${ARCH_LABEL}.dmg"
    cp -f "${dmg_file}" "${dest_dmg}"
    log "Copiado .dmg: ${dest_dmg}"
    COPIED=$((COPIED + 1))
  done < <(find "${BUNDLE_ROOT}/dmg" -maxdepth 1 -type f -name '*.dmg' -print0)
fi

if [[ ${COPIED} -eq 0 ]]; then
  err "Nenhum artefato .dmg ou .app foi encontrado em ${BUNDLE_ROOT}."
  exit 1
fi

cat <<EOF

[build-macos] Build concluído! Artefatos copiados para: ${RELEASE_DIR}

Nota sobre Gatekeeper (builds locais sem Apple Developer ID):
  Se o macOS exibir "AniBR está danificado" ou bloquear a abertura na primeira execução,
  remova o atributo de quarentena após copiar para /Applications:
    xattr -cr "/Applications/AniBR.app"
  (Opcional) Para assinatura ad-hoc manual:
    codesign --force --deep --sign - "/Applications/AniBR.app"
EOF
