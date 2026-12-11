# AniBR (Arch Linux Packaging)

Pacote nativo Arch Linux (`PKGBUILD`) para o **AniBR** (`v0.3.13`, binário `anipt`, identificador `br.com.anipt.desktop`).

Compatível com **Arch Linux**, **EndeavourOS**, **Manjaro**, **CachyOS** e **Garuda Linux** (`x86_64` e `aarch64`).

## Compilar e instalar com `makepkg -si`

1. Instale as ferramentas base (se ainda não estiverem instaladas):

```bash
sudo pacman -S --needed base-devel git
```

2. A partir deste diretório (`anibr-cinema-edition/packaging/arch`), execute:

```bash
makepkg -si
```

O `makepkg -si` resolve automaticamente as dependências (`webkit2gtk-4.1`, `gtk3`, `libayatana-appindicator`, `librsvg`, `openssl`, `gst-plugins-base`, `gst-plugins-good`, `rust`, `cargo`, `nodejs`, `npm`), compila o frontend Vite + backend Tauri v2 em modo release e instala o pacote `.pkg.tar.zst`.

> **Atenção:** nunca execute `makepkg` como `root`. Use seu usuário comum (com permissão `sudo`).

## Alternativa com script automatizado

Você também pode gerar o `.pkg.tar.zst` (e opcionalmente o `.AppImage`) copiando o resultado para `anibr-cinema-edition/release/`:

```bash
# A partir de anibr-cinema-edition/
./packaging/build-arch.sh --install-deps
# Ou compilando também o AppImage:
./packaging/build-arch.sh --with-appimage
```

## Dependências opcionais recomendadas

```bash
sudo pacman -S --needed mpv vlc gst-plugins-bad gst-plugins-ugly gst-libav
```

- `mpv` / `vlc`: integração de reprodução externa pelo AniBR.
- `gst-plugins-bad`, `gst-plugins-ugly`, `gst-libav`: codecs adicionais de vídeo no WebKitGTK.

## Solução rápida (Wayland / NVIDIA)

Se a janela abrir preta ou piscando em sessões Wayland com GPU NVIDIA, inicie com:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 anipt
```

## Desinstalação

```bash
sudo pacman -Rns anibr-cinema-os
```
