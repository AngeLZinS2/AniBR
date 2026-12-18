mod config;
mod database;
mod episode_ids;
mod models;
mod movie_ids;
mod media_duration;
#[cfg(test)]
mod movie_flow_tests;
mod player;
mod playback_requests;
mod provider;
mod anilist_client;
mod kitsu_identity;
mod stream_identity;
mod torrent;
mod translation;
mod updater;
use database::Database;
use models::*;
use std::sync::RwLock;
use tauri::State;
pub struct AppState {
    config: RwLock<config::Config>,
    db: Database,
}

#[tauri::command]
fn get_config(s: State<AppState>) -> Result<config::Config, String> {
    s.config
        .read()
        .map(|x| x.clone())
        .map_err(|_| "config lock poisoned".into())
}
#[tauri::command]
fn update_config(cfg: config::Config, s: State<AppState>) -> Result<(), String> {
    if !(1..=256).contains(&cfg.cache_quota_gb) {return Err("A quota de cache deve estar entre 1 e 256 GB.".into());}
    if !["comfortable","compact"].contains(&cfg.density.as_str()){return Err("Densidade inválida".into());}
    config::save(&cfg)?;
    *s.config
        .write()
        .map_err(|_| "config lock poisoned".to_string())? = cfg;
    Ok(())
}
#[tauri::command]
async fn search_anime(
    query: String,
    provider: Option<String>,
    s: State<'_, AppState>,
) -> Result<Vec<Anime>, String> {
    let p = provider.unwrap_or_else(|| s.config.read().unwrap().provider.clone());
    let addons = s.config.read().map_err(|_| "config lock poisoned".to_string())?.addons.clone();
    let r = provider::search(&query, &p, &addons).await?;
    s.db.save_search(&query, &p)?;
    Ok(r)
}
#[tauri::command]
async fn recent_releases() -> Result<Vec<Anime>, String> {
    provider::recent_releases().await
}
#[tauri::command]
async fn anilist_home() -> Result<HomeFeeds, String> {
    provider::anilist_home().await
}
#[tauri::command]
async fn query_anilist(query: String, variables: serde_json::Value) -> Result<serde_json::Value, String> {
    provider::query_anilist(&query, variables).await
}
fn open_external_program_for(target_os: &str) -> &'static str {
    match target_os {
        "windows" => "explorer.exe",
        "macos" => "open",
        _ => "xdg-open",
    }
}

fn spawn_external_url(url: &str) -> Result<(), String> {
    use std::process::{Command, Stdio};
    #[cfg(target_os = "windows")]
    {
        Command::new(open_external_program_for("windows"))
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new(open_external_program_for("macos"))
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        match Command::new(open_external_program_for("linux"))
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(_) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Command::new("gio")
                .args(["open", url])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string()),
            Err(err) => Err(err.to_string()),
        }
    }
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    let allowed = [
        "https://github.com/AngeLZinS2/AniPT",
        "https://github.com/AngeLZinS2/AniBR",
        "https://www.linkedin.com/in/angelo-neri-3921a72b9/",
    ]
    .contains(&url.as_str())
        || url.starts_with("https://github.com/AngeLZinS2/AniBR/releases");
    if !allowed {
        return Err("Link externo não permitido".into());
    }
    spawn_external_url(&url)
}
#[tauri::command]
async fn get_seasons(anime_id: String, provider: String) -> Result<Vec<Season>, String> {
    provider::seasons(&anime_id, &provider).await
}
#[tauri::command]
async fn get_episodes(
    anime_id: String,
    season: i64,
    provider: String,
    request_id: Option<String>,
) -> Result<Vec<Episode>, String> {
    playback_requests::request(request_id.as_deref())?.run(provider::episodes(&anime_id, season, &provider)).await?
}
#[tauri::command]
async fn get_streams(
    anime_id: String, episode_id: String, season: i64, episode_number: f64,
    language: String, provider: String, s: State<'_, AppState>,
) -> Result<StreamResolution, String> {
    resolve_streams(anime_id, episode_id, season, episode_number, language, provider, None, None, s).await
}
#[tauri::command]
async fn resolve_playback(
    anime_id: String, episode_id: String, season: i64, episode_number: f64,
    language: String, provider: String, request_id: String,
    on_progress: tauri::ipc::Channel<StreamProgress>, s: State<'_, AppState>,
) -> Result<StreamResolution, String> {
    resolve_streams(anime_id, episode_id, season, episode_number, language, provider, Some(request_id), Some(on_progress), s).await
}
async fn resolve_streams(
    anime_id: String,
    episode_id: String,
    season: i64,
    episode_number: f64,
    language: String,
    provider: String,
    request_id: Option<String>,
    on_progress: Option<tauri::ipc::Channel<StreamProgress>>,
    s: State<'_, AppState>,
) -> Result<StreamResolution, String> {
    let request = playback_requests::request(request_id.as_deref())?;
    request.check()?;
    let kind = provider.rsplit_once('|').map(|(_, kind)| kind).unwrap_or("anime").to_string();
    let mut addons = s.config.read().map_err(|_| "config lock poisoned".to_string())?.addons.clone();
    if let Some(spec) = provider.strip_prefix("addon:") {
        let base = spec.rsplit_once('|').map(|(base, _)| base).unwrap_or(spec);
        if !addons.iter().any(|item| item == base) { addons.push(base.into()); }
    }
    addons.sort_by_key(|url| if url.contains("animesub.duckdns.org") { 0 } else { 1 });
    let mut seen = std::collections::HashSet::new();
    addons.retain(|base| seen.insert(base.clone()));
    let mut queries = addons.into_iter().map(|base| (base, true)).collect::<Vec<_>>();
    if !provider.starts_with("addon:") { queries.insert(0, (provider.clone(), false)); }
    let total = queries.len();

    // Keep every identity lookup cancellable and complete verification before a
    // source can publish. Bare Kitsu movie IDs must not enter the series parser.
    let (identity, movie, mapped_episode) = request.run(async {
        let identity = provider::stream_season_identity(&anime_id).await?;
        let is_movie = match identity.as_ref() {
            Some(identity) => identity.is_movie,
            None => provider::is_canonical_movie(&episode_id).await?,
        };
        let movie = if is_movie {
            Some(provider::verified_movie_identity(&anime_id, &episode_id, season, episode_number).await?)
        } else {
            episode_ids::validate_requested_episode(&episode_id, season, episode_number)?;
            provider::validate_episode_identity(&anime_id, &episode_id).await?;
            None
        };
        let mapped = if movie.is_some() { None }
            else { provider::verified_episode_mapping(&episode_id, season, episode_number).await? };
        Ok::<_, String>((identity, movie, Ok::<_, String>(mapped)))
    }).await??;

    let mut resolution = StreamResolution {
        streams: Vec::new(), sources: Vec::new(), is_movie: movie.is_some(),
        expected_duration: movie.as_ref().and_then(|movie| movie.duration_seconds),
    };
    let publish = |resolution: &StreamResolution, completed, finished| {
        if let (Some(id), Some(channel)) = (&request_id, &on_progress) {
            let _ = channel.send(StreamProgress {
                request_id: id.clone(), streams: resolution.streams.clone(), sources: resolution.sources.clone(),
                is_movie: resolution.is_movie, expected_duration: resolution.expected_duration, completed, total, finished,
            });
        }
    };
    // This first event already tells the frontend the content is a movie, even
    // before any direct or torrent source returns a playable option.
    publish(&resolution, 0, false);
    playback_requests::run_bounded(queries, 4, &request, move |(base, addon)| {
        let preferred = kind.clone();
        let episode = episode_id.clone();
        let language = language.clone();
        let identity = identity.clone();
        let movie = movie.clone();
        let mapped_episode = mapped_episode.clone();
        async move {
            let host = if addon {
                reqwest::Url::parse(&base).ok().and_then(|url| url.host_str().map(str::to_string)).unwrap_or("Fonte externa".into())
            } else { base.clone() };
            let result = if addon {
                if let Some(movie) = movie.as_ref() {
                    provider::resolve_addon_movie(&base, movie, identity.as_ref()).await
                } else {
                    provider::resolve_addon_episode(&base, &preferred, &episode, &mapped_episode, identity.as_ref(), season, episode_number).await
                }
            } else { provider::streams(&episode, &language, &base).await.map(|streams| (streams, 0)) };
            match result {
                Ok((streams, rejected)) => {
                    let torrents = streams.iter().filter(|s| s.format == "Torrent").count();
                    let mut status = if streams.is_empty() { if movie.is_some() { "Respondeu sem opções compatíveis para este filme".into() } else { "Respondeu sem opções compatíveis para este episódio".into() } }
                        else { format!("{} vídeos diretos · {} torrents", streams.len() - torrents, torrents) };
                    let pending = streams.iter().filter(|stream| stream.requires_file_selection).count();
                    if pending > 0 { status.push_str(&format!(" · {pending} pacotes aguardam identificação automática do {}", if movie.is_some() { "filme" } else { "episódio" })); }
                    if rejected > 0 { status.push_str(&format!(" · {rejected} opções incompatíveis ou sem identificação suficiente descartadas")); }
                    (streams, SourceDiagnostic { source: host, status })
                }
                Err(error) => {
                    let status = if error.contains("aviso de bloqueio") { "Bloqueada por limite de requisições; vídeo de aviso descartado".into() } else { error };
                    (Vec::new(), SourceDiagnostic { source: host, status })
                }
            }
        }
    }, |(streams, diagnostic), completed, _| {
        resolution.streams.extend(streams);
        resolution.sources.push(diagnostic);
        deduplicate_streams(&mut resolution.streams);
        publish(&resolution, completed, false);
    }).await?;
    request.check()?;
    publish(&resolution, total, true);
    Ok(resolution)
}
#[derive(Clone, serde::Serialize)]
struct SourceDiagnostic { source: String, status: String }
#[derive(Clone, serde::Serialize)]
struct StreamResolution { streams: Vec<StreamSource>, sources: Vec<SourceDiagnostic>, is_movie: bool, expected_duration: Option<u64> }
#[derive(Clone, serde::Serialize)]
struct StreamProgress {
    request_id: String, streams: Vec<StreamSource>, sources: Vec<SourceDiagnostic>,
    is_movie: bool, expected_duration: Option<u64>, completed: usize, total: usize, finished: bool,
}
fn deduplicate_streams(streams:&mut Vec<StreamSource>){
    let mut seen=std::collections::HashSet::new();
    streams.retain(|stream|seen.insert((stream.source.clone(),stream.url.clone(),stream.language.clone(),stream.quality.clone(),stream.torrent_file_index)));
}
#[cfg(test)]
mod source_tests {
    use super::*;
    #[test]
    fn progressive_content_type_is_available_before_any_source_arrives() {
        for is_movie in [true, false] {
            let progress = StreamProgress {
                request_id: "movie-contract-fixture".into(), streams: Vec::new(), sources: Vec::new(),
                is_movie, expected_duration: is_movie.then_some(9300), completed: 0, total: 2, finished: false,
            };
            let value = serde_json::to_value(progress).unwrap();
            assert_eq!(value["is_movie"], is_movie);
            assert_eq!(value["expected_duration"], if is_movie { serde_json::json!(9300) } else { serde_json::Value::Null });
            assert_eq!(value["streams"], serde_json::json!([]));
            assert_eq!(value["completed"], 0);
            assert_eq!(value["finished"], false);
        }
    }
    #[test]
    fn addon_summary_includes_resource_specific_identifiers(){let summary=addon_summary(&serde_json::json!({"name":"Fixture","types":["anime"],"resources":["catalog",{"name":"stream","types":["series"],"idPrefixes":["kitsu:","tt"]}]}));assert_eq!(summary["prefixes"],serde_json::json!(["kitsu:","tt"]));assert_eq!(summary["types"],serde_json::json!(["anime","series"]));assert_eq!(summary["resources"],serde_json::json!(["catalog","stream"]));}
    #[test]
    fn keeps_multiple_sources_and_only_removes_exact_duplicate_options(){
        let make=|source:&str|StreamSource{source:source.into(),url:"https://example.test/ep.mp4".into(),quality:"1080p".into(),language:"Legendado".into(),format:"MP4".into(),is_hls:false,title:String::new(),seeders:None,episode_target:None,requires_file_selection:false,torrent_file_index:None};
        let mut streams=vec![make("Fonte A"),make("Fonte B"),make("Fonte A")];
        deduplicate_streams(&mut streams);
        assert_eq!(streams.len(),2);assert_eq!(streams[0].source,"Fonte A");assert_eq!(streams[1].source,"Fonte B");
    }
    #[test]
    fn open_external_selects_native_launcher_per_operating_system() {
        assert_eq!(open_external_program_for("windows"), "explorer.exe");
        assert_eq!(open_external_program_for("macos"), "open");
        assert_eq!(open_external_program_for("linux"), "xdg-open");
    }
    #[test]
    fn linux_webkit_dmabuf_guard_respects_user_env_and_only_triggers_on_wayland_nvidia() {
        assert!(should_disable_webkit_dmabuf(None, Some("wayland-0"), None, true));
        assert!(should_disable_webkit_dmabuf(None, None, Some("wayland"), true));
        assert!(!should_disable_webkit_dmabuf(Some("0"), Some("wayland-0"), None, true));
        assert!(!should_disable_webkit_dmabuf(Some("1"), Some("wayland-0"), None, true));
        assert!(!should_disable_webkit_dmabuf(None, Some("wayland-0"), None, false));
        assert!(!should_disable_webkit_dmabuf(None, None, Some("x11"), true));
    }
}
#[tauri::command]
async fn probe_streams(streams: Vec<StreamSource>) -> bool {
    for batch in streams.chunks(3) {
        let tasks=batch.iter().map(|stream|{let url=stream.url.clone();tauri::async_runtime::spawn(async move{provider::video_available(&url).await})}).collect::<Vec<_>>();
        for task in tasks { if task.await.unwrap_or(false){return true;} }
    }
    false
}
#[tauri::command]
fn list_favorites(s: State<AppState>) -> Result<Vec<Favorite>, String> {
    s.db.favorites()
}
#[tauri::command]
fn add_favorite(favorite: Favorite, s: State<AppState>) -> Result<(), String> {
    s.db.add_favorite(&favorite)
}
#[tauri::command]
fn remove_favorite(anime_id: String, provider: String, s: State<AppState>) -> Result<(), String> {
    s.db.remove_favorite(&anime_id, &provider)
}
#[tauri::command]
fn list_history(limit: Option<i64>, s: State<AppState>) -> Result<Vec<HistoryEntry>, String> {
    s.db.history(limit.unwrap_or(100).clamp(1, 1000))
}
#[tauri::command]
fn add_history(entry: HistoryEntry, s: State<AppState>) -> Result<(), String> {
    if !s.config.read().map_err(|_|"Configuração indisponível")?.history{return Ok(());}
    s.db.add_history(&entry)
}
#[tauri::command]
fn save_progress(entry: HistoryEntry, s: State<AppState>) -> Result<(), String> {
    if !s.config.read().map_err(|_|"Configuração indisponível")?.history{return Ok(());}
    s.db.save_progress(&entry)
}
#[tauri::command]
fn remove_progress(anime_id:String,provider:String,season:Option<i64>,episode:Option<f64>,s:State<AppState>)->Result<(),String>{s.db.remove_progress(&anime_id,&provider,season,episode)}
#[tauri::command]
fn export_progress(s:State<AppState>)->Result<Vec<HistoryEntry>,String>{s.db.history(100000)}
#[tauri::command]
fn list_anime_progress(anime_id:String,provider:String,s:State<AppState>)->Result<Vec<HistoryEntry>,String>{s.db.anime_progress(&anime_id,&provider)}
#[tauri::command]
fn import_progress(entries:Vec<HistoryEntry>,s:State<AppState>)->Result<(),String>{
    if entries.len()>100000||entries.iter().any(|e|e.anime_id.is_empty()||e.provider.is_empty()||e.season<1||!e.episode.is_finite()||e.episode<=0.0||e.timestamp<0||e.duration<0){return Err("Progresso importado inválido".into());}
    s.db.import_user_data(&entries,&[])
}
#[tauri::command]
fn import_user_data(entries:Vec<HistoryEntry>,favorites:Vec<Favorite>,s:State<AppState>)->Result<(),String>{
    if entries.len()>100000||favorites.len()>10000||entries.iter().any(|e|e.anime_id.is_empty()||e.provider.is_empty()||e.season<1||!e.episode.is_finite()||e.episode<=0.0||e.timestamp<0||e.duration<0)||favorites.iter().any(|f|f.anime_id.is_empty()||f.provider.is_empty()){return Err("Backup inválido".into());}
    s.db.import_user_data(&entries,&favorites)
}
#[tauri::command]
fn data_location(s:State<AppState>)->Result<String,String>{Ok(format!("Configuração: {} · Histórico e favoritos: {} · Lista e sinopses: armazenamento local do WebView.",config::app_dir().display(),s.config.read().map_err(|_|"Configuração indisponível")?.database_path))}
fn addon_summary(manifest:&serde_json::Value)->serde_json::Value{
    let resources:Vec<String>=manifest.get("resources").and_then(|v|v.as_array()).into_iter().flatten().filter_map(|v|v.as_str().or_else(||v.get("name").and_then(|n|n.as_str()))).map(str::to_owned).collect();
    let collect=|key:&str|{let mut values:Vec<String>=manifest.get(key).and_then(|v|v.as_array()).into_iter().flatten().chain(manifest.get("resources").and_then(|v|v.as_array()).into_iter().flatten().flat_map(|r|r.get(key).and_then(|v|v.as_array()).into_iter().flatten())).filter_map(|v|v.as_str().map(str::to_owned)).collect();values.sort();values.dedup();values};
    serde_json::json!({"name":manifest.get("name").and_then(|v|v.as_str()).unwrap_or("Fonte externa"),"resources":resources,"prefixes":collect("idPrefixes"),"types":collect("types")})
}
#[tauri::command]
async fn inspect_addon(url:String,s:State<'_,AppState>)->Result<serde_json::Value,String>{
    if !s.config.read().map_err(|_|"Configuração indisponível")?.addons.contains(&url){return Err("Fonte não instalada".into());}
    let base=url.trim_end_matches('/').trim_end_matches("/manifest.json");
    let manifest:serde_json::Value=reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).build().map_err(|_|"Cliente indisponível")?.get(format!("{base}/manifest.json")).send().await.map_err(|_|"A fonte não respondeu")?.error_for_status().map_err(|_|"A fonte retornou um erro HTTP")?.json().await.map_err(|_|"Manifesto inválido")?;
    let mut summary=addon_summary(&manifest);
    if let Err(status)=provider::configured_manifest(&manifest) {summary["catalog_status"]=serde_json::Value::String(status);}
    if let Some(status)=provider::native_catalog_status(base,&manifest).await {summary["catalog_status"]=serde_json::Value::String(status);}
    Ok(summary)
}
#[tauri::command]
fn get_progress(anime_id: String, provider: String, season: i64, episode: f64, s: State<AppState>) -> Result<Option<HistoryEntry>, String> {
    s.db.progress(&anime_id, &provider, season, episode)
}
#[tauri::command]
fn clear_history(s: State<AppState>) -> Result<(), String> {
    s.db.clear_history()
}
#[tauri::command]
fn recent_searches(s: State<AppState>) -> Result<Vec<String>, String> {
    s.db.searches()
}
#[tauri::command]
fn available_players() -> Vec<String> {
    player::available()
}
#[tauri::command]
fn list_addons(s: State<AppState>) -> Result<Vec<String>, String> {
    Ok(s.config.read().map_err(|_| "config lock poisoned".to_string())?.addons.clone())
}
#[tauri::command]
async fn add_addon(url: String, s: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let base=url.trim().trim_end_matches('/').trim_end_matches("/manifest.json").to_string();
    if !(base.starts_with("https://") || base.starts_with("http://")) { return Err("Use uma URL http:// ou https:// válida".into()); }
    let manifest_url=format!("{base}/manifest.json");
    let manifest:serde_json::Value=reqwest::Client::new().get(manifest_url).send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().await.map_err(|e|e.to_string())?;
    if manifest.get("id").and_then(|v|v.as_str()).is_none() || manifest.get("name").and_then(|v|v.as_str()).is_none() { return Err("Manifesto incompatível: id e name são obrigatórios".into()); }
    provider::configured_manifest(&manifest)?;
    let mut cfg=s.config.write().map_err(|_|"config lock poisoned".to_string())?;
    if !cfg.addons.contains(&base) {
        let is_stream_only = manifest.get("catalogs").and_then(|v|v.as_array()).map(|x|x.is_empty()).unwrap_or(false)
            && manifest.get("resources").and_then(|v|v.as_array()).map(|items|items.iter().any(|r|r.as_str()==Some("stream") || r.get("name").and_then(|v|v.as_str())==Some("stream"))).unwrap_or(false);
        if is_stream_only { cfg.addons.insert(0, base); } else { cfg.addons.push(base); }
        config::save(&cfg)?;
    }
    Ok(manifest)
}
#[tauri::command]
fn remove_addon(url: String, s: State<AppState>) -> Result<(), String> {
    let mut cfg=s.config.write().map_err(|_|"config lock poisoned".to_string())?;
    cfg.addons.retain(|x|x!=&url); config::save(&cfg)
}
#[tauri::command]
fn play_stream(options: PlayerOptions, s: State<AppState>) -> Result<(), String> {
    let d = s
        .config
        .read()
        .map_err(|_| "config lock poisoned".to_string())?
        .player
        .clone();
    player::play(options, &d)
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn should_disable_webkit_dmabuf(
    existing_dmabuf_env: Option<&str>,
    wayland_display: Option<&str>,
    xdg_session_type: Option<&str>,
    has_nvidia_driver: bool,
) -> bool {
    if existing_dmabuf_env.is_some_and(|v| !v.trim().is_empty()) {
        return false;
    }
    let is_wayland = wayland_display.is_some_and(|v| !v.trim().is_empty())
        || xdg_session_type.is_some_and(|v| v.eq_ignore_ascii_case("wayland"));
    is_wayland && has_nvidia_driver
}

#[cfg(target_os = "linux")]
fn configure_linux_webview_env() {
    let existing = std::env::var("WEBKIT_DISABLE_DMABUF_RENDERER").ok();
    let wayland_display = std::env::var("WAYLAND_DISPLAY").ok();
    let xdg_session_type = std::env::var("XDG_SESSION_TYPE").ok();
    let has_nvidia = std::path::Path::new("/proc/driver/nvidia/version").exists();
    if should_disable_webkit_dmabuf(
        existing.as_deref(),
        wayland_display.as_deref(),
        xdg_session_type.as_deref(),
        has_nvidia,
    ) {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    configure_linux_webview_env();
    let cfg = config::load().expect("failed to load AniPT config");
    let db = Database::open(&cfg.database_path).expect("failed to open AniPT database");
    tauri::Builder::default()
        .manage(AppState {
            config: RwLock::new(cfg),
            db,
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            query_anilist,
            open_external,
            update_config,
            remove_progress,
            export_progress,
            list_anime_progress,
            import_progress,
            import_user_data,
            data_location,
            inspect_addon,
            translation::translate_synopsis_segment,
            torrent::torrent_cache_info,
            torrent::clear_torrent_cache,
            search_anime,
            recent_releases,
            anilist_home,
            get_seasons,
            get_episodes,
            get_streams,
            resolve_playback,
            playback_requests::cancel_playback_request,
            probe_streams,
            torrent::prepare_torrent,
            torrent::start_torrent,
            torrent::stop_torrent,
            torrent::torrent_stats,
            list_favorites,
            add_favorite,
            remove_favorite,
            list_history,
            add_history,
            save_progress,
            get_progress,
            clear_history,
            recent_searches,
            available_players,
            list_addons,
            add_addon,
            remove_addon,
            play_stream,
            updater::check_for_updates,
            updater::download_and_install_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running AniPT");
}
