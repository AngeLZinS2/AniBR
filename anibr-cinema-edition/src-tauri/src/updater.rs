use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    cmp::Ordering,
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
use tauri::ipc::Channel;

pub const GITHUB_OWNER: &str = "AngeLZinS2";
pub const GITHUB_REPO: &str = "AniBR";
pub const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/AngeLZinS2/AniBR/releases/latest";
pub const RELEASES_LIST_URL: &str =
    "https://api.github.com/repos/AngeLZinS2/AniBR/releases?per_page=10";
pub const ALLOWED_DOWNLOAD_PREFIX: &str =
    "https://github.com/AngeLZinS2/AniBR/releases/download/";
const USER_AGENT: &str = concat!("AniBR/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseAssetInfo {
    pub name: String,
    pub download_url: String,
    pub size: u64,
    pub content_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: String,
    pub release_url: String,
    pub platform: String,
    pub install_mode: String,
    pub recommended_asset: Option<ReleaseAssetInfo>,
    pub checksum_url: Option<String>,
    pub assets: Vec<ReleaseAssetInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDownloadProgress {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInstallResult {
    pub downloaded_path: String,
    pub sha256_verified: bool,
    pub launched: bool,
    pub requires_restart: bool,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    content_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

pub fn parse_semver(raw: &str) -> Option<SemVer> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        return None;
    }
    let without_build = trimmed.split('+').next().unwrap_or(trimmed);
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) if !p.trim().is_empty() => (c, Some(p.trim().to_string())),
        Some((c, _)) => (c, None),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(SemVer {
        major,
        minor,
        patch,
        pre,
    })
}

fn compare_prerelease(a: &str, b: &str) -> Ordering {
    let mut a_parts = a.split('.');
    let mut b_parts = b.split('.');
    loop {
        match (a_parts.next(), b_parts.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ap), Some(bp)) => {
                let ord = match (ap.parse::<u64>(), bp.parse::<u64>()) {
                    (Ok(an), Ok(bn)) => an.cmp(&bn),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => ap.cmp(bp),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let (Some(l), Some(c)) = (parse_semver(latest), parse_semver(current)) else {
        return false;
    };
    match (l.major, l.minor, l.patch).cmp(&(c.major, c.minor, c.patch)) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => match (&l.pre, &c.pre) {
            (None, Some(_)) => true,
            (Some(_), None) => false,
            (Some(lp), Some(cp)) => compare_prerelease(lp, cp) == Ordering::Greater,
            (None, None) => false,
        },
    }
}

pub fn validate_download_url(url: &str) -> Result<(), String> {
    if !url.starts_with(ALLOWED_DOWNLOAD_PREFIX) {
        return Err(format!(
            "Endereço de atualização não permitido. Apenas downloads de {}/{} são aceitos.",
            GITHUB_OWNER, GITHUB_REPO
        ));
    }
    Ok(())
}

pub fn sanitize_filename(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err("Nome de arquivo ou tag inválido na atualização.".into());
    }
    Ok(trimmed.to_string())
}

pub fn parse_sha256_for_asset(sums_content: &str, asset_name: &str) -> Option<String> {
    for line in sums_content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let hash = parts.next()?.trim();
        let rest = parts
            .next()?
            .trim()
            .trim_start_matches('*')
            .trim_start_matches("./");
        if rest == asset_name
            && hash.len() == 64
            && hash.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn find_asset(
    assets: &[ReleaseAssetInfo],
    predicate: impl Fn(&str) -> bool,
) -> Option<ReleaseAssetInfo> {
    assets
        .iter()
        .find(|asset| {
            let lower = asset.name.to_ascii_lowercase();
            lower != "sha256sums.txt" && predicate(&lower)
        })
        .cloned()
}

pub fn select_recommended_asset(
    assets: &[ReleaseAssetInfo],
    os: &str,
    arch: &str,
    linux_distro: Option<&str>,
) -> (Option<ReleaseAssetInfo>, &'static str) {
    match os {
        "windows" => {
            if let Some(a) = find_asset(assets, |n| n.ends_with("-setup.exe")) {
                return (Some(a), "installer");
            }
            if let Some(a) = find_asset(assets, |n| n.ends_with(".msi")) {
                return (Some(a), "installer");
            }
            if let Some(a) = find_asset(assets, |n| n.contains("portable") && n.ends_with(".exe")) {
                return (Some(a), "portable");
            }
            if let Some(a) = find_asset(assets, |n| n.ends_with(".exe")) {
                return (Some(a), "installer");
            }
            (None, "manual")
        }
        "macos" => {
            let apple_silicon = arch == "aarch64";
            let arch_match = if apple_silicon {
                find_asset(assets, |n| {
                    n.ends_with(".dmg")
                        && (n.contains("apple-silicon")
                            || n.contains("arm64")
                            || n.contains("aarch64"))
                })
            } else {
                find_asset(assets, |n| {
                    n.ends_with(".dmg")
                        && (n.contains("intel") || n.contains("x64") || n.contains("x86_64"))
                })
            };
            if let Some(a) = arch_match.or_else(|| find_asset(assets, |n| n.ends_with(".dmg"))) {
                return (Some(a), "dmg");
            }
            (None, "manual")
        }
        "linux" => {
            let distro = linux_distro.unwrap_or("").to_ascii_lowercase();
            if distro.contains("arch")
                || distro.contains("manjaro")
                || distro.contains("endeavour")
                || distro.contains("garuda")
                || distro.contains("cachyos")
            {
                if let Some(a) = find_asset(assets, |n| n.ends_with(".pkg.tar.zst")) {
                    return (Some(a), "package");
                }
            }
            if distro.contains("fedora")
                || distro.contains("rhel")
                || distro.contains("centos")
                || distro.contains("opensuse")
                || distro.contains("nobara")
            {
                if let Some(a) = find_asset(assets, |n| n.ends_with(".rpm")) {
                    return (Some(a), "package");
                }
            }
            if distro.contains("debian")
                || distro.contains("ubuntu")
                || distro.contains("mint")
                || distro.contains("pop")
                || distro.contains("elementary")
                || distro.contains("zorin")
            {
                if let Some(a) = find_asset(assets, |n| n.ends_with(".deb")) {
                    return (Some(a), "package");
                }
            }
            if let Some(a) = find_asset(assets, |n| n.ends_with(".appimage")) {
                return (Some(a), "appimage");
            }
            if let Some(a) = find_asset(assets, |n| n.ends_with(".deb")) {
                return (Some(a), "package");
            }
            if let Some(a) = find_asset(assets, |n| n.ends_with(".rpm")) {
                return (Some(a), "package");
            }
            (None, "manual")
        }
        _ => (None, "manual"),
    }
}

fn detect_linux_distro() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let content = fs::read_to_string("/etc/os-release").ok()?;
        let mut combined = String::new();
        for line in content.lines() {
            if line.starts_with("ID=") || line.starts_with("ID_LIKE=") {
                combined.push(' ');
                combined.push_str(line.split_once('=').map(|(_, v)| v).unwrap_or(""));
            }
        }
        let cleaned = combined.replace('"', "").trim().to_string();
        if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

fn updates_dir(tag_name: &str) -> Result<PathBuf, String> {
    let safe_tag = sanitize_filename(tag_name)?;
    let base = dirs::data_local_dir()
        .or_else(dirs::cache_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("AniBR")
        .join("updates")
        .join(safe_tag);
    fs::create_dir_all(&base).map_err(|e| format!("Não foi possível preparar a pasta de atualização: {e}"))?;
    Ok(base)
}

fn build_http_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("Falha ao inicializar cliente HTTP: {e}"))
}

fn truncate_notes(raw: &str, max_chars: usize) -> String {
    let trimmed = raw.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let prefix: String = trimmed.chars().take(max_chars).collect();
    format!("{prefix}…")
}

async fn fetch_latest_github_release(client: &reqwest::Client) -> Result<GitHubRelease, String> {
    let resp = client
        .get(LATEST_RELEASE_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Não foi possível consultar o GitHub Releases: {e}"))?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        let list_resp = client
            .get(RELEASES_LIST_URL)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| format!("Não foi possível listar as releases do GitHub: {e}"))?;
        if !list_resp.status().is_success() {
            return Err(format!(
                "GitHub Releases respondeu com HTTP {}.",
                list_resp.status().as_u16()
            ));
        }
        let releases: Vec<GitHubRelease> = list_resp
            .json()
            .await
            .map_err(|e| format!("Resposta inválida do GitHub Releases: {e}"))?;
        return releases
            .into_iter()
            .find(|r| !r.draft && !r.prerelease)
            .ok_or_else(|| "Nenhuma release estável foi publicada ainda no GitHub.".to_string());
    }

    if !resp.status().is_success() {
        return Err(format!(
            "GitHub Releases respondeu com HTTP {}.",
            resp.status().as_u16()
        ));
    }

    resp.json::<GitHubRelease>()
        .await
        .map_err(|e| format!("Não foi possível ler os dados da release: {e}"))
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    let client = build_http_client(15)?;
    let release = fetch_latest_github_release(&client).await?;

    let checksum_url = release
        .assets
        .iter()
        .find(|asset| asset.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .map(|asset| asset.browser_download_url.clone())
        .filter(|url| validate_download_url(url).is_ok());

    let assets: Vec<ReleaseAssetInfo> = release
        .assets
        .into_iter()
        .filter(|asset| !asset.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .filter(|asset| validate_download_url(&asset.browser_download_url).is_ok())
        .map(|asset| ReleaseAssetInfo {
            name: asset.name,
            download_url: asset.browser_download_url,
            size: asset.size,
            content_type: asset
                .content_type
                .unwrap_or_else(|| "application/octet-stream".into()),
        })
        .collect();

    let linux_distro = detect_linux_distro();
    let (recommended_asset, install_mode) = select_recommended_asset(
        &assets,
        std::env::consts::OS,
        std::env::consts::ARCH,
        linux_distro.as_deref(),
    );

    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let latest_version = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    let update_available = is_newer_version(&latest_version, &current_version);
    let platform = if let Some(distro) = linux_distro {
        format!("{}/{} ({})", std::env::consts::OS, std::env::consts::ARCH, distro)
    } else {
        format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH)
    };

    Ok(UpdateCheckResult {
        current_version,
        latest_version,
        tag_name: release.tag_name.clone(),
        update_available,
        release_name: release
            .name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(release.tag_name),
        release_notes: truncate_notes(release.body.as_deref().unwrap_or(""), 12_000),
        published_at: release.published_at.unwrap_or_default(),
        release_url: release.html_url,
        platform,
        install_mode: install_mode.to_string(),
        recommended_asset,
        checksum_url,
        assets,
    })
}

fn spawn_installer(dest: &Path, asset_name: &str) -> Result<bool, String> {
    let lower = asset_name.to_ascii_lowercase();

    #[cfg(target_os = "windows")]
    {
        if lower.ends_with(".msi") {
            Command::new("msiexec")
                .arg("/i")
                .arg(dest)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("Não foi possível abrir o instalador MSI: {e}"))?;
        } else {
            Command::new(dest)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("Não foi possível iniciar o instalador: {e}"))?;
        }
        return Ok(true);
    }

    #[cfg(target_os = "macos")]
    {
        let _ = lower;
        Command::new("open")
            .arg(dest)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Não foi possível abrir o pacote de atualização no macOS: {e}"))?;
        return Ok(true);
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::fs::PermissionsExt;
        if lower.ends_with(".appimage") {
            if let Ok(meta) = fs::metadata(dest) {
                let mut perms = meta.permissions();
                perms.set_mode(0o755);
                let _ = fs::set_permissions(dest, perms);
            }
        }
        let target = if lower.ends_with(".appimage") {
            dest.parent().unwrap_or(dest)
        } else {
            dest
        };
        let spawned = Command::new("xdg-open")
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .or_else(|_| {
                Command::new("gio")
                    .arg("open")
                    .arg(target)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            })
            .map_err(|e| format!("Arquivo salvo, mas não foi possível abrir automaticamente: {e}"))?;
        let _ = spawned;
        return Ok(true);
    }
}

#[tauri::command]
pub async fn download_and_install_update(
    asset_name: String,
    download_url: String,
    tag_name: String,
    checksum_url: Option<String>,
    on_progress: Channel<UpdateDownloadProgress>,
) -> Result<UpdateInstallResult, String> {
    validate_download_url(&download_url)?;
    if let Some(ref sum_url) = checksum_url {
        validate_download_url(sum_url)?;
    }
    let safe_name = sanitize_filename(&asset_name)?;
    let dir = updates_dir(&tag_name)?;
    let dest_path = dir.join(&safe_name);
    let part_path = dir.join(format!("{safe_name}.part"));

    let _ = on_progress.send(UpdateDownloadProgress {
        stage: "downloading".into(),
        downloaded: 0,
        total: 0,
        percent: 0,
        message: format!("Conectando ao GitHub Releases para baixar {safe_name}…"),
    });

    let client = build_http_client(300)?;
    let mut response = client
        .get(&download_url)
        .send()
        .await
        .map_err(|e| format!("Falha ao baixar a atualização: {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "Download da atualização retornou HTTP {}.",
            response.status().as_u16()
        ));
    }

    let total = response.content_length().unwrap_or(0);
    let file = fs::File::create(&part_path)
        .map_err(|e| format!("Não foi possível criar arquivo temporário: {e}"))?;
    let mut writer = BufWriter::new(file);
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut last_percent: u8 = 0;
    let mut last_emitted_bytes: u64 = 0;

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!("Conexão interrompida durante o download: {e}")
        })?
    {
        if let Err(e) = writer.write_all(&chunk) {
            let _ = fs::remove_file(&part_path);
            return Err(format!("Falha ao gravar arquivo de atualização: {e}"));
        }
        hasher.update(&chunk);
        downloaded = downloaded.saturating_add(chunk.len() as u64);

        let percent = if total > 0 {
            ((downloaded.saturating_mul(100) / total).min(100)) as u8
        } else {
            0
        };
        if percent >= last_percent.saturating_add(2)
            || downloaded.saturating_sub(last_emitted_bytes) >= 262_144
        {
            last_percent = percent;
            last_emitted_bytes = downloaded;
            let _ = on_progress.send(UpdateDownloadProgress {
                stage: "downloading".into(),
                downloaded,
                total,
                percent,
                message: format!("Baixando {safe_name}…"),
            });
        }
    }

    if let Err(e) = writer.flush() {
        let _ = fs::remove_file(&part_path);
        return Err(format!("Falha ao finalizar gravação do instalador: {e}"));
    }
    drop(writer);

    let computed_sha = hex::encode(hasher.finalize());
    let mut sha256_verified = false;

    if let Some(sum_url) = checksum_url {
        let _ = on_progress.send(UpdateDownloadProgress {
            stage: "verifying".into(),
            downloaded,
            total: total.max(downloaded),
            percent: 100,
            message: "Verificando assinatura SHA-256 (SHA256SUMS.txt)…".into(),
        });

        let sum_resp = client
            .get(&sum_url)
            .send()
            .await
            .map_err(|e| {
                let _ = fs::remove_file(&part_path);
                format!("Não foi possível baixar SHA256SUMS.txt: {e}")
            })?;
        if !sum_resp.status().is_success() {
            let _ = fs::remove_file(&part_path);
            return Err(format!(
                "SHA256SUMS.txt retornou HTTP {}. Download descartado.",
                sum_resp.status().as_u16()
            ));
        }
        let sums_body = sum_resp.text().await.map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!("Não foi possível ler SHA256SUMS.txt: {e}")
        })?;
        let expected_sha = parse_sha256_for_asset(&sums_body, &safe_name).ok_or_else(|| {
            let _ = fs::remove_file(&part_path);
            format!("Checksum SHA-256 para {safe_name} não encontrado em SHA256SUMS.txt.")
        })?;

        if expected_sha != computed_sha {
            let _ = fs::remove_file(&part_path);
            return Err(
                "Falha na verificação SHA-256 do instalador. O download foi descartado por segurança."
                    .into(),
            );
        }
        sha256_verified = true;
    }

    if dest_path.exists() {
        let _ = fs::remove_file(&dest_path);
    }
    fs::rename(&part_path, &dest_path)
        .map_err(|e| format!("Não foi possível mover o arquivo baixado: {e}"))?;

    let _ = on_progress.send(UpdateDownloadProgress {
        stage: "launching".into(),
        downloaded,
        total: total.max(downloaded),
        percent: 100,
        message: format!("Iniciando {safe_name}…"),
    });

    let launched = spawn_installer(&dest_path, &safe_name)?;

    let _ = on_progress.send(UpdateDownloadProgress {
        stage: "done".into(),
        downloaded,
        total: total.max(downloaded),
        percent: 100,
        message: "Atualização pronta e iniciada!".into(),
    });

    let path_str = dest_path.to_string_lossy().into_owned();
    Ok(UpdateInstallResult {
        downloaded_path: path_str,
        sha256_verified,
        launched,
        requires_restart: true,
        message: if sha256_verified {
            format!("Integridade SHA-256 confirmada. {safe_name} foi iniciado!")
        } else {
            format!("{safe_name} foi baixado e iniciado!")
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_assets() -> Vec<ReleaseAssetInfo> {
        [
            "AniBR_0.3.14_x64-setup.exe",
            "AniBR_0.3.14_x64_en-US.msi",
            "AniBR-v0.3.14-windows-x64-portable.exe",
            "AniBR-v0.3.14-macos-apple-silicon.dmg",
            "AniBR-v0.3.14-macos-intel.dmg",
            "AniBR_0.3.14_amd64.deb",
            "AniBR-0.3.14-1.x86_64.rpm",
            "anibr-cinema-os-0.3.14-1-x86_64.pkg.tar.zst",
            "AniBR_0.3.14_amd64.AppImage",
            "SHA256SUMS.txt",
        ]
        .into_iter()
        .map(|name| ReleaseAssetInfo {
            name: name.to_string(),
            download_url: format!("{ALLOWED_DOWNLOAD_PREFIX}v0.3.14/{name}"),
            size: 1024,
            content_type: "application/octet-stream".into(),
        })
        .collect()
    }

    #[test]
    fn semver_comparison_handles_tags_and_prereleases() {
        assert!(is_newer_version("v0.3.14", "0.3.13"));
        assert!(is_newer_version("0.4.0", "0.3.99"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(!is_newer_version("v0.3.13", "0.3.13"));
        assert!(!is_newer_version("v0.3.12", "0.3.13"));
        assert!(is_newer_version("0.3.14", "0.3.14-beta.1"));
        assert!(!is_newer_version("0.3.14-beta.1", "0.3.14"));
        assert!(is_newer_version("0.3.14-rc.2", "0.3.14-rc.1"));
    }

    #[test]
    fn validates_download_urls_and_filenames() {
        assert!(validate_download_url(
            "https://github.com/AngeLZinS2/AniBR/releases/download/v0.3.13/AniBR_0.3.13_x64-setup.exe"
        )
        .is_ok());
        assert!(validate_download_url(
            "https://github.com/OtherUser/AniBR/releases/download/v0.3.13/setup.exe"
        )
        .is_err());
        assert!(validate_download_url(
            "http://github.com/AngeLZinS2/AniBR/releases/download/v0.3.13/setup.exe"
        )
        .is_err());
        assert!(sanitize_filename("AniBR_0.3.13_x64-setup.exe").is_ok());
        assert!(sanitize_filename("../evil.exe").is_err());
        assert!(sanitize_filename("dir/evil.exe").is_err());
        assert!(sanitize_filename("").is_err());
    }

    #[test]
    fn parses_sha256sums_correctly() {
        let content = "\
ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789  AniBR_0.3.14_x64-setup.exe\n\
1111111111111111111111111111111111111111111111111111111111111111 *AniBR_0.3.14_amd64.deb\n";
        assert_eq!(
            parse_sha256_for_asset(content, "AniBR_0.3.14_x64-setup.exe").as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789")
        );
        assert_eq!(
            parse_sha256_for_asset(content, "AniBR_0.3.14_amd64.deb").as_deref(),
            Some("1111111111111111111111111111111111111111111111111111111111111111")
        );
        assert_eq!(parse_sha256_for_asset(content, "missing.exe"), None);
    }

    #[test]
    fn selects_right_asset_per_os_arch_and_linux_distro() {
        let assets = sample_assets();

        let (win, win_mode) = select_recommended_asset(&assets, "windows", "x86_64", None);
        assert_eq!(win.unwrap().name, "AniBR_0.3.14_x64-setup.exe");
        assert_eq!(win_mode, "installer");

        let (arm_mac, mac_mode) = select_recommended_asset(&assets, "macos", "aarch64", None);
        assert_eq!(
            arm_mac.unwrap().name,
            "AniBR-v0.3.14-macos-apple-silicon.dmg"
        );
        assert_eq!(mac_mode, "dmg");

        let (intel_mac, _) = select_recommended_asset(&assets, "macos", "x86_64", None);
        assert_eq!(intel_mac.unwrap().name, "AniBR-v0.3.14-macos-intel.dmg");

        let (arch_lin, lin_mode) = select_recommended_asset(&assets, "linux", "x86_64", Some("arch"));
        assert_eq!(
            arch_lin.unwrap().name,
            "anibr-cinema-os-0.3.14-1-x86_64.pkg.tar.zst"
        );
        assert_eq!(lin_mode, "package");

        let (fed_lin, _) = select_recommended_asset(&assets, "linux", "x86_64", Some("fedora"));
        assert_eq!(fed_lin.unwrap().name, "AniBR-0.3.14-1.x86_64.rpm");

        let (deb_lin, _) =
            select_recommended_asset(&assets, "linux", "x86_64", Some("ubuntu debian"));
        assert_eq!(deb_lin.unwrap().name, "AniBR_0.3.14_amd64.deb");

        let (unknown_lin, app_mode) =
            select_recommended_asset(&assets, "linux", "x86_64", Some("nixos"));
        assert_eq!(unknown_lin.unwrap().name, "AniBR_0.3.14_amd64.AppImage");
        assert_eq!(app_mode, "appimage");
    }
}
