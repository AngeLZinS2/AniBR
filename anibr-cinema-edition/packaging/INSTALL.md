# Guia de Instalação e Compilação — AniBR (`v0.3.12`)

Este guia traz os comandos prontos para instalar ou compilar o **AniBR** (`productName: AniBR`, binário `anipt`, identificador `br.com.anipt.desktop`) no **macOS** e no **Linux** (**Debian/Ubuntu**, **Fedora** e **Arch Linux**).

---

## Pré-requisitos gerais para compilar do código-fonte

- **Node.js 20 LTS+** e **npm**
- **Rust (stable) + Cargo** via [`rustup`](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  source "$HOME/.cargo/env"
  ```
- Repositório clonado:
  ```bash
  git clone https://github.com/AngeLZinS2/AniPT.git
  cd AniPT/anibr-cinema-edition
  ```

---

## macOS (Apple Silicon M1/M2/M3/M4 e Intel x64)

### Instalar a partir do `.dmg`

1. Baixe o instalador correspondente à sua arquitetura nos Releases do GitHub:
   - Apple Silicon (M1–M4): `AniBR-v0.3.12-macos-apple-silicon.dmg`
   - Intel (x86_64): `AniBR-v0.3.12-macos-intel.dmg`
2. Abra o `.dmg` e arraste **AniBR.app** para a pasta **Aplicativos (`/Applications`)**.
3. **Gatekeeper (builds locais / sem notarização Apple Developer ID):** se o macOS bloquear a abertura ou mostrar aviso de aplicativo não verificado, remova o atributo de quarentena no Terminal:
   ```bash
   xattr -cr "/Applications/AniBR.app"
   ```
   Se quiser aplicar assinatura ad-hoc local:
   ```bash
   codesign --force --deep --sign - "/Applications/AniBR.app"
   ```

### Compilar localmente no macOS

1. Instale as Xcode Command Line Tools e Node.js 20+:
   ```bash
   xcode-select --install
   brew install node@20
   ```
2. Execute o script de build:
   ```bash
   # Arquitetura nativa do seu Mac (detecta Apple Silicon ou Intel automaticamente)
   ./packaging/build-macos.sh --install-deps --adhoc-sign

   # Ou escolha um alvo específico:
   ./packaging/build-macos.sh --target apple-silicon --install-deps
   ./packaging/build-macos.sh --target intel --install-deps
   ./packaging/build-macos.sh --target universal --install-deps
   ```
   Os arquivos `.dmg` e `.app.tar.gz` são salvos em `anibr-cinema-edition/release/`.

### Player externo opcional no macOS

```bash
brew install mpv
# ou
brew install --cask vlc
```

---

## Debian / Ubuntu / Linux Mint / Pop!_OS

### Instalar pacote pronto (`.deb` ou `.AppImage`)

```bash
# Pacote .deb (recomendado)
sudo apt-get update
sudo apt-get install -y ./AniBR_*.deb

# Ou executar via AppImage
chmod +x ./AniBR_*.AppImage
./AniBR_*.AppImage
```

> Em Ubuntu 22.04+ / 24.04, para executar `.AppImage` sem FUSE instalado, use `./AniBR_*.AppImage --appimage-extract-and-run` ou instale `libfuse2t64` / `libfuse2`.

### Compilar localmente (`.deb` + `.AppImage`)

```bash
# 1. Instalar dependências Tauri v2 + GStreamer
sudo apt-get update
sudo apt-get install -y \
  build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libwebkit2gtk-4.1-dev \
  libgtk-3-dev patchelf pkg-config \
  libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev

# 2. Compilar e copiar pacotes para anibr-cinema-edition/release/
./packaging/build-debian.sh
# (ou ./packaging/build-debian.sh --install-deps)
```

### Dependências opcionais (player externo e codecs)

```bash
sudo apt-get install -y mpv gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav
```

---

## Fedora

### Instalar pacote pronto (`.rpm` ou `.AppImage`)

```bash
# Pacote .rpm (recomendado)
sudo dnf install -y ./AniBR-*.rpm

# Ou executar via AppImage
chmod +x ./AniBR_*.AppImage
./AniBR_*.AppImage
```

### Compilar localmente (`.rpm` + `.AppImage`)

```bash
# 1. Instalar dependências Tauri v2 + RPM + GStreamer
sudo dnf install -y \
  webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel gtk3-devel \
  patchelf rpm-build pkgconf-pkg-config \
  gstreamer1-devel gstreamer1-plugins-base-devel \
  gcc gcc-c++ make nodejs npm

# 2. Compilar e copiar pacotes para anibr-cinema-edition/release/
./packaging/build-fedora.sh
# (ou ./packaging/build-fedora.sh --install-deps)
```

### Dependências opcionais (player externo e codecs)

```bash
sudo dnf install -y mpv gstreamer1-plugins-good gstreamer1-plugins-bad-free
```

---

## Arch Linux / Manjaro / EndeavourOS / CachyOS

### Compilar e instalar via `PKGBUILD` (`makepkg -si`)

```bash
sudo pacman -S --needed base-devel git
cd packaging/arch
makepkg -si
```

### Instalar um pacote `.pkg.tar.zst` pré-compilado

```bash
sudo pacman -U ./anibr-cinema-os-0.3.12-1-*.pkg.tar.zst
```

### Compilar com o script automatizado (`.pkg.tar.zst` e opcional `.AppImage`)

```bash
# Apenas pacote nativo Arch (.pkg.tar.zst)
./packaging/build-arch.sh --install-deps

# Pacote nativo + instalar automaticamente
./packaging/build-arch.sh --install-deps --install

# Pacote nativo + AppImage
./packaging/build-arch.sh --install-deps --with-appimage
```

### Dependências opcionais (player externo e codecs)

```bash
sudo pacman -S --needed mpv vlc gst-plugins-bad gst-plugins-ugly gst-libav
```

---

## Solução de problemas no Linux (WebKitGTK / Wayland / NVIDIA)

- **Tela preta ou cintilação em Wayland com GPU NVIDIA:**
  ```bash
  WEBKIT_DISABLE_DMABUF_RENDERER=1 anipt
  ```
- **AppImage não abre por falta de FUSE:**
  ```bash
  ./AniBR_*.AppImage --appimage-extract-and-run
  ```
- **Reprodução em player externo (`mpv` / `vlc`):** basta ter `mpv` ou `vlc` instalado no `PATH` (ou em `/Applications` no macOS) para abrir episódios diretamente pelo AniBR.
