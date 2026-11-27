use crate::models::PlayerOptions;
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerLaunch {
    Binary(PathBuf),
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Flatpak {
        flatpak: PathBuf,
        app_id: &'static str,
    },
}

fn is_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .map(|meta| meta.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn find_in_path_list(name: &str, path_var: Option<&std::ffi::OsStr>, is_windows: bool) -> Option<PathBuf> {
    let exe = if is_windows && !name.to_ascii_lowercase().ends_with(".exe") {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    let paths = path_var?;
    for dir in std::env::split_paths(paths) {
        let candidate = dir.join(&exe);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn flatpak_app_id(name: &str) -> Option<&'static str> {
    match name {
        "mpv" => Some("io.mpv.Mpv"),
        "vlc" => Some("org.videolan.VLC"),
        _ => None,
    }
}

pub fn candidate_paths_for_os(
    name: &str,
    target_os: &str,
    home: Option<&Path>,
    local_app_data: Option<&Path>,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    match target_os {
        "macos" => match name {
            "mpv" => {
                out.push(PathBuf::from("/opt/homebrew/bin/mpv"));
                out.push(PathBuf::from("/usr/local/bin/mpv"));
                out.push(PathBuf::from("/Applications/mpv.app/Contents/MacOS/mpv"));
                if let Some(home) = home {
                    out.push(home.join("Applications/mpv.app/Contents/MacOS/mpv"));
                }
                out.push(PathBuf::from("/opt/local/bin/mpv"));
            }
            "vlc" => {
                out.push(PathBuf::from("/Applications/VLC.app/Contents/MacOS/VLC"));
                if let Some(home) = home {
                    out.push(home.join("Applications/VLC.app/Contents/MacOS/VLC"));
                }
                out.push(PathBuf::from("/opt/homebrew/bin/vlc"));
                out.push(PathBuf::from("/usr/local/bin/vlc"));
            }
            _ => {}
        },
        "linux" => match name {
            "mpv" | "vlc" => {
                out.push(PathBuf::from("/usr/bin").join(name));
                out.push(PathBuf::from("/usr/local/bin").join(name));
                out.push(PathBuf::from("/snap/bin").join(name));
                if let Some(home) = home {
                    out.push(home.join(".local/bin").join(name));
                }
            }
            _ => {}
        },
        "windows" => match name {
            "vlc" => {
                out.push(PathBuf::from(r"C:\Program Files\VideoLAN\VLC\vlc.exe"));
                out.push(PathBuf::from(r"C:\Program Files (x86)\VideoLAN\VLC\vlc.exe"));
                if let Some(local) = local_app_data {
                    out.push(local.join("Programs").join("VLC").join("vlc.exe"));
                }
            }
            "mpv" => {
                out.push(PathBuf::from(r"C:\mpv\mpv.exe"));
                out.push(PathBuf::from(r"C:\Program Files\mpv\mpv.exe"));
                if let Some(local) = local_app_data {
                    out.push(local.join("Programs").join("mpv").join("mpv.exe"));
                }
                if let Some(home) = home {
                    out.push(home.join("scoop").join("shims").join("mpv.exe"));
                }
            }
            _ => {}
        },
        _ => {}
    }
    out
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn flatpak_app_installed_in(app_id: &str, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| root.join("app").join(app_id).is_dir())
}

#[cfg(target_os = "linux")]
fn find_flatpak(name: &str) -> Option<PlayerLaunch> {
    let app_id = flatpak_app_id(name)?;
    let flatpak = find_in_path_list("flatpak", std::env::var_os("PATH").as_deref(), false)
        .or_else(|| {
            let p = PathBuf::from("/usr/bin/flatpak");
            is_executable(&p).then_some(p)
        })?;
    let mut roots = vec![PathBuf::from("/var/lib/flatpak")];
    if let Some(user_dir) = std::env::var_os("FLATPAK_USER_DIR") {
        roots.push(PathBuf::from(user_dir));
    }
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".local/share/flatpak"));
    }
    flatpak_app_installed_in(app_id, &roots).then_some(PlayerLaunch::Flatpak { flatpak, app_id })
}

fn find(name: &str) -> Option<PlayerLaunch> {
    if let Some(bin) = find_in_path_list(name, std::env::var_os("PATH").as_deref(), cfg!(windows)) {
        return Some(PlayerLaunch::Binary(bin));
    }
    let home = dirs::home_dir();
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    for candidate in candidate_paths_for_os(
        name,
        std::env::consts::OS,
        home.as_deref(),
        local_app_data.as_deref(),
    ) {
        if is_executable(&candidate) {
            return Some(PlayerLaunch::Binary(candidate));
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(launch) = find_flatpak(name) {
        return Some(launch);
    }
    None
}

pub fn available() -> Vec<String> {
    ["mpv", "vlc"]
        .iter()
        .filter(|x| find(x).is_some())
        .map(|x| x.to_string())
        .collect()
}

pub fn build_player_args(name: &str, o: &PlayerOptions) -> Vec<String> {
    let title = format!(
        "{} — S{:02}E{} [{}]",
        o.anime_title, o.season, o.episode, o.quality
    );
    let mut args = vec![o.url.clone()];
    if name == "mpv" {
        args.push(format!("--title={title}"));
        if o.fullscreen {
            args.push("--fullscreen".into());
        }
        if o.start_at > 0 {
            args.push(format!("--start={}", o.start_at));
        }
    } else {
        args.push(format!("--meta-title={title}"));
        if o.fullscreen {
            args.push("--fullscreen".into());
        }
        if o.start_at > 0 {
            args.push(format!("--start-time={}", o.start_at));
        }
    }
    args
}

pub fn play(o: PlayerOptions, default: &str) -> Result<(), String> {
    if o.url.trim().is_empty() {
        return Err("URL do vídeo é obrigatória".into());
    }
    let requested = o.player.as_deref().unwrap_or(default);
    let (name, launch) = [requested, "mpv", "vlc"]
        .into_iter()
        .find_map(|n| find(n).map(|p| (n, p)))
        .ok_or("Instale mpv ou VLC para reproduzir vídeos")?;
    let args = build_player_args(name, &o);
    let mut c = match launch {
        PlayerLaunch::Binary(path) => Command::new(path),
        PlayerLaunch::Flatpak { flatpak, app_id } => {
            let mut cmd = Command::new(flatpak);
            cmd.arg("run").arg(app_id);
            cmd
        }
    };
    c.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_candidates_cover_homebrew_apple_silicon_intel_and_app_bundles() {
        let home = Path::new("/Users/angelo");
        let mpv = candidate_paths_for_os("mpv", "macos", Some(home), None);
        assert!(mpv.contains(&PathBuf::from("/opt/homebrew/bin/mpv")));
        assert!(mpv.contains(&PathBuf::from("/usr/local/bin/mpv")));
        assert!(mpv.contains(&PathBuf::from("/Applications/mpv.app/Contents/MacOS/mpv")));
        assert!(mpv.contains(&home.join("Applications/mpv.app/Contents/MacOS/mpv")));

        let vlc = candidate_paths_for_os("vlc", "macos", Some(home), None);
        assert!(vlc.contains(&PathBuf::from("/Applications/VLC.app/Contents/MacOS/VLC")));
        assert!(vlc.contains(&PathBuf::from("/opt/homebrew/bin/vlc")));
    }

    #[test]
    fn linux_candidates_cover_native_snap_user_and_flatpak_ids() {
        let home = Path::new("/home/angelo");
        let mpv = candidate_paths_for_os("mpv", "linux", Some(home), None);
        assert!(mpv.contains(&PathBuf::from("/usr/bin/mpv")));
        assert!(mpv.contains(&PathBuf::from("/usr/local/bin/mpv")));
        assert!(mpv.contains(&PathBuf::from("/snap/bin/mpv")));
        assert!(mpv.contains(&home.join(".local/bin/mpv")));
        assert_eq!(flatpak_app_id("mpv"), Some("io.mpv.Mpv"));
        assert_eq!(flatpak_app_id("vlc"), Some("org.videolan.VLC"));
        assert_eq!(flatpak_app_id("unknown"), None);
    }

    #[test]
    fn windows_candidates_cover_program_files_and_user_installs() {
        let home = Path::new(r"C:\Users\Angelo");
        let local = Path::new(r"C:\Users\Angelo\AppData\Local");
        let vlc = candidate_paths_for_os("vlc", "windows", Some(home), Some(local));
        assert!(vlc.contains(&PathBuf::from(r"C:\Program Files\VideoLAN\VLC\vlc.exe")));
        assert!(vlc.contains(&local.join("Programs").join("VLC").join("vlc.exe")));
        let mpv = candidate_paths_for_os("mpv", "windows", Some(home), Some(local));
        assert!(mpv.contains(&PathBuf::from(r"C:\Program Files\mpv\mpv.exe")));
        assert!(mpv.contains(&home.join("scoop").join("shims").join("mpv.exe")));
    }

    #[test]
    fn flatpak_detection_checks_app_directories() {
        let root = std::env::temp_dir().join(format!("anibr-flatpak-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("app").join("io.mpv.Mpv")).unwrap();
        assert!(flatpak_app_installed_in("io.mpv.Mpv", &[root.clone()]));
        assert!(!flatpak_app_installed_in("org.videolan.VLC", &[root.clone()]));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_player_binary_in_path_list() {
        let dir = std::env::temp_dir().join(format!("anibr-path-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(if cfg!(windows) { "mpv.exe" } else { "mpv" });
        std::fs::write(&file, b"stub").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let joined = std::env::join_paths([&dir]).unwrap();
        let found = find_in_path_list("mpv", Some(joined.as_os_str()), cfg!(windows));
        assert_eq!(found, Some(file));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn builds_expected_arguments_for_mpv_and_vlc() {
        let options = PlayerOptions {
            url: "http://127.0.0.1:9999/video.mp4".into(),
            anime_title: "Frieren".into(),
            season: 1,
            episode: 4.0,
            language: "Legendado".into(),
            quality: "1080p".into(),
            fullscreen: true,
            start_at: 95,
            player: None,
        };
        assert_eq!(
            build_player_args("mpv", &options),
            vec![
                "http://127.0.0.1:9999/video.mp4",
                "--title=Frieren — S01E4 [1080p]",
                "--fullscreen",
                "--start=95",
            ]
        );
        assert_eq!(
            build_player_args("vlc", &options),
            vec![
                "http://127.0.0.1:9999/video.mp4",
                "--meta-title=Frieren — S01E4 [1080p]",
                "--fullscreen",
                "--start-time=95",
            ]
        );
    }
}
