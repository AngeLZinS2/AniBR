## AniBR — Edição Multiplataforma Desktop (Windows, macOS & Linux)

Descubra animes, acompanhe lançamentos, organize sua coleção e assista em português com privacidade **100% local** (SQLite + JSON no seu dispositivo, sem conta obrigatória).

- 🌐 **Site oficial:** https://anibr.playdb.info/
- 📖 **Guia de instalação e compilação (macOS & Linux):** [`anibr-cinema-edition/packaging/INSTALL.md`](anibr-cinema-edition/packaging/INSTALL.md)
- 📋 **Histórico de versões:** [`CHANGELOG.md`](CHANGELOG.md)

---

### 📦 Downloads por Sistema Operacional

| Sistema | Arquitetura / Distro | Arquivo recomendado |
| --- | --- | --- |
| **Windows** | 64 bits (`x64`) | `AniBR_*_x64-setup.exe` (NSIS), `*.msi` ou `AniBR-*-windows-x64-portable.zip` |
| **macOS** | Apple Silicon (`M1–M4` / `arm64`) | `AniBR-*-macos-apple-silicon.dmg` ou `.app.tar.gz` |
| **macOS** | Intel (`x64`) | `AniBR-*-macos-intel.dmg` ou `.app.tar.gz` |
| **Linux (Debian / Ubuntu / Mint / Pop!_OS)** | `amd64` | `AniBR_*.deb` ou `AniBR_*.AppImage` |
| **Linux (Fedora)** | `x86_64` | `AniBR-*.rpm` ou `AniBR_*.AppImage` |
| **Linux (Arch / Manjaro / CachyOS / EndeavourOS)** | `x86_64` | `anibr-cinema-os-*.pkg.tar.zst` |

> **Nota para macOS (Gatekeeper em builds não notarizadas):** após mover `AniBR.app` para `/Applications`, caso o macOS bloqueie a abertura inicial, execute no Terminal:
> ```bash
> xattr -cr "/Applications/AniBR.app"
> ```

---

### 🔐 Verificação de Integridade (SHA-256)

Todos os artefatos desta release acompanham o manifesto `SHA256SUMS.txt`. Confira antes de instalar:

- **Linux / macOS:**
  ```bash
  sha256sum -c SHA256SUMS.txt
  # no macOS caso não tenha sha256sum: shasum -a 256 -c SHA256SUMS.txt
  ```
- **Windows (PowerShell):**
  ```powershell
  Get-FileHash .\AniBR_* -Algorithm SHA256
  ```
