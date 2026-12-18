# Changelog

Todas as mudanças relevantes do **AniBR** seguem o formato [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e versionamento [SemVer 2.0.0](https://semver.org/).

## [0.3.14] - 2026-12-17

### Adicionado
- **Seletor de episódios em gaveta translúcida e bandeja lateral no player:**
  - Gaveta direita em vidro fumê translúcido (`backdrop-filter`) exibindo título centralizado, botão de fechar `>`, ano e duração, sinopse compactada e lista rolável com miniaturas 16:9, títulos e datas por episódio.
  - Bandeja flutuante no canto direito do player revelada ao mover o mouse (somente para séries), com atalho para abrir e fechar a gaveta.
- **Sistema nativo de atualização via GitHub Releases (`AngeLZinS2/AniBR`):**
  - Verificação automática em segundo plano com notificação discreta, selo de novidade e aba dedicada em **Configurações → Atualizações**.
  - Seleção automática do pacote recomendado por sistema operacional/arquitetura/distro (Windows, macOS, Linux `.deb`/`.rpm`/`.pkg.tar.zst`/`.AppImage`), download com progresso em tempo real e validação obrigatória de integridade contra `SHA256SUMS.txt`.
- **Site público atualizado para `0.3.14` (`https://anibr.playdb.info/`):**
  - Links e checksums SHA-256 atualizados para `AniBR-0.3.14-Setup.exe` e `AniBR-0.3.14-Portable.zip`.

## [0.3.13] - 2026-12-11

### Adicionado
- **Compatibilidade completa Multi-OS (macOS, Linux e Windows):**
  - Detecção nativa de players externos (`mpv` e `vlc`) em macOS (`/Applications`, Homebrew, `PATH`), Linux (nativo, Snap, Flatpak) e Windows.
  - Abertura segura de links/pastas externos por sistema (`open` no macOS, `xdg-open`/`gio open` no Linux, `explorer.exe` no Windows).
  - Prevenção segura de artefatos no Linux Wayland + NVIDIA (`WEBKIT_DISABLE_DMABUF_RENDERER=1` somente quando necessário, respeitando variáveis do usuário) e fallback de diretórios de cache/SQLite cross-platform.
  - Atalhos adaptativos no frontend (`⌘K` no macOS, `Ctrl+K` no Windows/Linux), fallback `webkit*` para tela cheia e stack de fontes nativas por plataforma.
- **Empacotamento nativo e Pipeline CI/CD Multi-OS (`Build AniBR`):**
  - Scripts dedicados em `anibr-cinema-edition/packaging/` para Debian/Ubuntu (`.deb`, `.AppImage`), Fedora (`.rpm`, `.AppImage`), Arch Linux (`PKGBUILD`, `.pkg.tar.zst`) e macOS (`.dmg`, `.app.tar.gz` para Apple Silicon e Intel), além de guia em `INSTALL.md`.
  - Workflow `.github/workflows/build-cinema-os.yml` gerando instaladores, pacotes e `SHA256SUMS.txt` automaticamente em tags `v*`.
- **Site de apresentação AniBR redesenhado (`https://anibr.playdb.info/`):**
  - Palco 3D interativo com portal Torii neon, grade cibernética e pétalas de sakura (`cinema3d.js`) com suporte a `prefers-reduced-motion`.
  - Topo responsivo otimizado para Desktop e Mobile e visor interativo com a abertura vetorial `"Olá."` + faixas diagonais de cenas de anime (`welcome-preview.js`).

### Alterado
- Marca unificada exclusivamente como **AniBR** em todo o aplicativo desktop, site de apresentação, scripts de empacotamento e workflows.
- Sincronizados `package-lock.json`, `PKGBUILD` e documentação para `0.3.13` com links atualizados para `https://github.com/AngeLZinS2/AniBR`.

## [0.3.12] - 2026-10-23

### Adicionado
- Nova interface desktop com barra lateral de navegação, seletor de temas, artes incorporadas de catálogo, ficha técnica detalhada (`Estúdio`, `Personagens & Voice Actors`, `Staff`) e Passaporte de Perfil local com cálculo real de XP/Ranks.
- Comercial de apresentação 1080p em PT-BR e suporte a upload de avatar personalizado.

## [0.3.7] - 2026-10-16

### Corrigido
- Identidade verificada de episódios/filmes entre fontes e pacotes torrent, suporte a legendas ASS/SSA embutidas via `jassub`, reprodução durante indisponibilidade do AniList e refinamento do player centralizado.
