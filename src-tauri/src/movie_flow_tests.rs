//! Contract-level movie tests. All HTTP is served from an ephemeral loopback
//! addon; no public provider, title search or private addon configuration is used.
use crate::{models::StreamSource, movie_ids, provider, stream_identity};
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

struct MockAddon {
    base: String,
    paths: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    server: Option<JoinHandle<()>>,
}

impl MockAddon {
    fn new(manifest: Value) -> Self { Self::fixture(manifest, false) }
    fn with_media(manifest: Value) -> Self { Self::fixture(manifest, true) }
    fn fixture(manifest: Value, media: bool) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        // The path also makes manifest cache keys unique if the OS reuses a port.
        let base = format!(
            "http://{}/movie-fixture-{}",
            listener.local_addr().unwrap(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let paths = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let server_paths = Arc::clone(&paths);
        let server_stop = Arc::clone(&stop);
        let media_base = base.clone();
        let server = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(20);
            while !server_stop.load(Ordering::Relaxed) && Instant::now() < deadline {
                let (mut socket, _) = match listener.accept() {
                    Ok(connection) => connection,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    Err(_) => break,
                };
                // Windows accepted sockets can inherit the listener nonblocking mode.
                socket.set_nonblocking(false).unwrap();
                let _ = socket.set_read_timeout(Some(Duration::from_secs(2)));
                let mut request = Vec::new();
                let mut chunk = [0; 1024];
                while request.len() < 8192 && !request.windows(4).any(|bytes| bytes == b"\r\n\r\n")
                {
                    match socket.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(count) => request.extend_from_slice(&chunk[..count]),
                    }
                }
                let path = String::from_utf8_lossy(&request)
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_owned();
                server_paths.lock().unwrap().push(path.clone());
                if media && path.ends_with(".m3u8") {
                    // Every source label claims the selected movie. Only the
                    // actual VOD runtime exposes the wrongly served TV episode.
                    let body = if path.ends_with("/episode.m3u8") {
                        "#EXTM3U\n#EXTINF:724.0159565,\nfirst.ts\n#EXTINF:724.0159565,\nsecond.ts\n#EXT-X-ENDLIST\n"
                    } else if path.ends_with("/feature.m3u8") {
                        "#EXTM3U\n#EXTINF:4641.664,\nfirst.ts\n#EXTINF:4641.664,\nsecond.ts\n#EXT-X-ENDLIST\n"
                    } else {
                        "#EXTM3U\n#EXTINF:24,\nfirst.ts\n"
                    };
                    let _ = write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: application/vnd.apple.mpegurl\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                    continue;
                }
                let (status, body) = if path.ends_with("/manifest.json") {
                    ("200 OK", manifest.clone())
                } else if path.contains("/meta/") {
                    (
                        "200 OK",
                        json!({"meta": {
                            "id": "kitsu:49001", "type": "movie", "name": "Demon Slayer: Infinity Castle",
                            "imdb_id": "tt32820897", "runtime": "155 min"
                        }}),
                    )
                } else if path.contains("/stream/") {
                    (
                        "200 OK",
                        if media { json!({"streams": [
                            {"name":"1080p Dub", "title":"Demon Slayer: Infinity Castle", "url":format!("{media_base}/episode.m3u8")},
                            {"name":"1080p Dub", "title":"Demon Slayer: Infinity Castle", "url":format!("{media_base}/feature.m3u8")},
                            {"name":"1080p Sub", "title":"Demon Slayer: Infinity Castle", "url":format!("{media_base}/unknown.mp4")},
                            {"name":"1080p Sub", "title":"Demon Slayer: Infinity Castle", "url":format!("{media_base}/live.m3u8")},
                            {"name":"1080p Torrent", "title":"Demon Slayer: Infinity Castle", "infoHash":"0123456789012345678901234567890123456789"}
                        ]}) } else { json!({"streams": [{
                            "name": "Movie fixture 1080p", "title": "Demon Slayer: Infinity Castle T01 EP01",
                            "url": "https://example.test/movie.mp4"
                        }]}) },
                    )
                } else {
                    ("404 Not Found", json!({"error": "unexpected fixture path"}))
                };
                let body = body.to_string();
                let _ = write!(socket, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        Self {
            base,
            paths,
            stop,
            server: Some(server),
        }
    }

    fn paths(&self) -> Vec<String> {
        self.paths.lock().unwrap().clone()
    }
}

impl Drop for MockAddon {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(server) = self.server.take() {
            let _ = server.join();
        }
    }
}

fn movie() -> movie_ids::MovieIdentity {
    movie_ids::MovieIdentity {
        canonical_id: "kitsu:49001".into(),
        imdb_id: Some("tt32820897".into()),
        title: "Demon Slayer: Infinity Castle".into(),
        duration_seconds: None,
    }
}

#[test]
fn addon_movie_metadata_without_video_array_becomes_one_canonical_entry() {
    let addon = MockAddon::new(json!({"resources": ["meta"], "types": ["anime"]}));
    tauri::async_runtime::block_on(async {
        let entries = provider::episodes("kitsu:49001", 1, &format!("addon:{}|anime", addon.base))
            .await
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "kitsu:49001");
        assert_eq!(entries[0].title, "Demon Slayer: Infinity Castle");
        assert!(entries[0].is_movie);
        assert_eq!(entries[0].duration, 9300);
        assert_eq!(entries[0].season, 1);
        assert_eq!(entries[0].number, 1.0);
    });
    let paths = addon.paths();
    assert_eq!(paths.len(), 1);
    assert!(paths[0].ends_with("/meta/anime/kitsu%3A49001.json"));
}

#[test]
fn imdb_movie_addon_receives_bare_imdb_movie_resource_never_episode_coordinates() {
    let addon = MockAddon::new(json!({
        "resources": [{"name": "stream", "types": ["movie"], "idPrefixes": ["tt"]}],
        "types": ["movie"], "idPrefixes": ["tt"]
    }));
    tauri::async_runtime::block_on(async {
        let (id, kind) = provider::source_movie_query(&addon.base, &movie())
            .await
            .unwrap();
        assert_eq!(id, "tt32820897");
        assert_eq!(kind, "movie");
        let (streams, rejected) = provider::resolve_addon_movie(&addon.base, &movie(), None)
            .await
            .unwrap();
        assert_eq!(streams.len(), 1);
        assert_eq!(rejected, 0);
        assert!(streams[0].episode_target.is_none());
    });
    let paths = addon.paths();
    assert_eq!(
        paths
            .iter()
            .filter(|path| path.ends_with("/manifest.json"))
            .count(),
        1
    );
    assert!(paths
        .iter()
        .any(|path| path.ends_with("/stream/movie/tt32820897.json")));
    assert!(paths.iter().all(|path| !path.contains("/series/")
        && !path.contains("%3A1%3A1")
        && !path.contains(":1:1")));
}

#[test]
fn kitsu_movie_addons_receive_bare_canonical_id_for_their_declared_resource_type() {
    for kind in ["movie", "anime"] {
        let addon = MockAddon::new(json!({
            "resources": [{"name": "stream", "types": [kind], "idPrefixes": ["kitsu:"]}],
            "types": [kind], "idPrefixes": ["kitsu:"]
        }));
        tauri::async_runtime::block_on(async {
            let (id, query_kind) = provider::source_movie_query(&addon.base, &movie())
                .await
                .unwrap();
            assert_eq!(id, "kitsu:49001");
            assert_eq!(query_kind, kind);
            let (streams, rejected) = provider::resolve_addon_movie(&addon.base, &movie(), None)
                .await
                .unwrap();
            assert_eq!(streams.len(), 1);
            assert_eq!(rejected, 0);
        });
        let expected = format!("/stream/{kind}/kitsu%3A49001.json");
        let paths = addon.paths();
        assert!(paths.iter().any(|path| path.ends_with(&expected)));
        assert!(paths
            .iter()
            .all(|path| !path.contains("%3A49001%3A1") && !path.contains("/series/")));
    }
}

#[test]
fn movie_media_runtime_vetoes_wrong_video_despite_correct_labels_without_guessing_unknown() {
    let addon = MockAddon::with_media(json!({
        "resources": ["stream"], "types": ["movie"], "idPrefixes": ["tt"]
    }));
    tauri::async_runtime::block_on(async {
        let mut selected = movie();
        selected.duration_seconds = Some(9300);
        let (streams, rejected) = provider::resolve_addon_movie(&addon.base, &selected, None).await.unwrap();
        assert_eq!(rejected, 1);
        assert_eq!(streams.len(), 4);
        // Keep original order, unknown (unavailable/live) and torrent options;
        // unknown duration is never reinterpreted as evidence of compatibility.
        assert!(streams[0].url.ends_with("/feature.m3u8"));
        assert!(streams[1].url.ends_with("/unknown.mp4"));
        assert!(streams[2].url.ends_with("/live.m3u8"));
        assert_eq!(streams[3].format, "Torrent");
        assert!(streams.iter().all(|source| source.title == "Demon Slayer: Infinity Castle"));
        assert!(!streams.iter().any(|source| source.url.ends_with("/episode.m3u8")));
        let media_queries = addon.paths().iter().filter(|path| path.ends_with(".m3u8") || path.ends_with(".mp4")).count();
        assert_eq!(media_queries, 4);
        selected.duration_seconds = None;
        let (unprobed, rejected) = provider::resolve_addon_movie(&addon.base, &selected, None).await.unwrap();
        assert_eq!(unprobed.len(), 5);
        assert_eq!(rejected, 0);
        assert_eq!(addon.paths().iter().filter(|path| path.ends_with(".m3u8") || path.ends_with(".mp4")).count(), media_queries);
    });
}

#[test]
fn series_only_addons_are_never_queried_for_a_movie() {
    let addon = MockAddon::new(json!({
        "resources": ["stream"], "types": ["series"], "idPrefixes": ["tt", "kitsu:"]
    }));
    tauri::async_runtime::block_on(async {
        assert!(provider::source_movie_query(&addon.base, &movie())
            .await
            .is_err());
        assert!(provider::resolve_addon_movie(&addon.base, &movie(), None)
            .await
            .is_err());
        // A movie exception must not loosen the existing episode guard.
        assert!(
            provider::episode_support(&addon.base, "series", "tt32820897")
                .await
                .is_err()
        );
        assert!(provider::episode_support(&addon.base, "movie", "opaque-id")
            .await
            .is_err());
    });
    assert!(addon
        .paths()
        .iter()
        .all(|path| path.ends_with("/manifest.json")));
}

fn source(label: &str) -> StreamSource {
    StreamSource {
        url: "https://example.test/movie.mp4".into(),
        quality: label.into(),
        language: "Legendado".into(),
        format: "MP4".into(),
        is_hls: false,
        source: "Fixture".into(),
        torrent_file_index: None,
        requires_file_selection: false,
        title: label.into(),
        seeders: None,
        episode_target: None,
    }
}

fn identity() -> stream_identity::SeasonIdentity {
    stream_identity::SeasonIdentity::from_media(&json!({
        "format": "MOVIE", "title": {"english": "Spirited Away", "romaji": "Sen to Chihiro no Kamikakushi"}
    })).unwrap()
}

#[test]
fn movie_filter_allows_feature_and_artificial_first_entry_but_rejects_series_coordinates() {
    let identity = identity();
    for label in [
        "Spirited Away 1080p",
        "Spirited Away 1920x1080",
        "Spirited Away 3840x2160",
        "T01 EP01 · Spirited Away",
        "Spirited Away S01E01",
        "Spirited Away 1x1",
        "1080p Legendado",
    ] {
        let mut streams = vec![source(label)];
        assert_eq!(
            stream_identity::filter_movie_streams(&mut streams, Some(&identity)),
            0,
            "rejected {label}"
        );
        assert_eq!(streams.len(), 1);
    }
    for label in [
        "Spirited Away T02 EP01",
        "Spirited Away S01E02",
        "Spirited Away 2x1",
        "Spirited Away Season 2",
        "Spirited Away S01-S03 Complete Collection",
        "Spirited Away Complete Collection",
    ] {
        let mut streams = vec![source(label)];
        assert_eq!(
            stream_identity::filter_movie_streams(&mut streams, Some(&identity)),
            1,
            "accepted {label}"
        );
        assert!(streams.is_empty());
    }
}

#[test]
fn movie_filter_rejects_explicit_complete_tv_series_labels() {
    let identity = identity();
    for label in [
        "Spirited Away Complete Series",
        "Spirited Away S01 Complete",
        "Spirited Away Temporada completa",
    ] {
        let mut streams = vec![source(label)];
        assert_eq!(
            stream_identity::filter_movie_streams(&mut streams, Some(&identity)),
            1,
            "accepted TV collection {label}"
        );
        assert!(streams.is_empty());
    }
}

#[test]
#[ignore = "live public movie metadata and Fenix source; run explicitly"]
fn live_movies_use_feature_ids_and_return_media() {
    tauri::async_runtime::block_on(async {
        for (anime,canonical,imdb) in [
            ("anilist:178788","kitsu:49001","tt32820897"),
            ("anilist:21519","kitsu:11614","tt5311514"),
            ("anilist:199","kitsu:176","tt0245429"),
        ] {
            let entries=provider::episodes(anime,1,"addon:https://anime-kitsu.strem.fun|anime").await.unwrap();
            assert_eq!(entries.len(),1);
            let entry=&entries[0];
            assert!(entry.is_movie);assert_eq!(entry.id,canonical);assert_ne!(entry.title,"Episode 1");
            let identity=provider::stream_season_identity(anime).await.unwrap().unwrap();
            assert!(identity.is_movie);
            let movie=provider::verified_movie_identity(anime,canonical,1,1.0).await.unwrap();
            assert_eq!(movie.imdb_id.as_deref(),Some(imdb));
            assert!(provider::is_canonical_movie(canonical).await.unwrap());
            let (id,kind)=provider::source_movie_query("https://fenixflix.fenixhub.online",&movie).await.unwrap();
            assert_eq!(id,imdb);assert_eq!(kind,"movie");
            let (streams,rejected)=provider::resolve_addon_movie("https://fenixflix.fenixhub.online",&movie,Some(&identity)).await.unwrap();
            assert!(!streams.is_empty(),"No options for {anime}");
            let expected = movie.duration_seconds.expect("movie runtime must be explicit in canonical metadata");
            assert_eq!(entry.duration as u64, expected);
            let mut measured = Vec::new();
            for stream in &streams {
                if let Some(actual) = crate::media_duration::probe(stream).await {
                    assert!(!crate::media_duration::contradicts(expected, actual), "contradictory movie media retained for {anime}: expected={expected}, actual={actual}");
                    measured.push(actual);
                }
            }
            println!("{anime}: canonical runtime={expected}s, measured media runtimes={measured:?}; unmeasured={}", streams.len()-measured.len());
            if let Ok(directory)=std::env::var("ANIBR_TEST_MOVIE_MEDIA_DIRECTORY") {
                std::fs::create_dir_all(&directory).unwrap();
                std::fs::write(std::path::Path::new(&directory).join(format!("movie-{}-resolved.json",anime.replace(':',"-"))),serde_json::to_vec(&streams).unwrap()).unwrap();
            }
            assert!(!measured.is_empty(),"No measurable movie media for {anime}");
            println!("{anime}: movie ID verified, {} options, {rejected} incompatible options rejected",streams.len());
        }
    });
}

#[test]
#[ignore = "live AniList availability and authoritative Kitsu recovery; run explicitly"]
fn live_anilist_outage_recovers_canonical_playback_identity() {
    tauri::async_runtime::block_on(async {
        let unavailable = match provider::query_anilist("query Availability { Media(id:21459,type:ANIME){id} }", json!({})).await {
            Err(error) if crate::anilist_client::is_unavailable(&error) => { println!("Availability: {error}"); true },
            Ok(_) => { println!("AniList recovered; local HTTP fixtures cover the outage scenario."); false },
            Err(error) => panic!("Unexpected catalog validation failure: {error}"),
        };
        for (anime, canonical, global, is_movie) in [
            ("anilist:21459", "kitsu:11469", Some(1), false),
            ("anilist:100166", "kitsu:13881", Some(3), false),
            ("anilist:178788", "kitsu:49001", None, true),
        ] {
            assert_eq!(crate::kitsu_identity::canonical_id(anime).await.unwrap(), canonical);
            let identity = provider::stream_season_identity(anime).await.unwrap().unwrap();
            assert_eq!(identity.is_movie, is_movie);
            if anime=="anilist:21459" { assert!(!identity.has_prequel, "complete Kitsu relationships must retain first-part evidence"); }
            if anime=="anilist:100166" { assert!(identity.has_prequel); }
            let entries=provider::episodes(anime,1,"addon:https://anime-kitsu.strem.fun|anime").await.unwrap();
            let first=entries.iter().find(|episode|episode.number==1.0).unwrap();
            assert!(!first.air_date.is_empty(), "release date is required by the outage UI fallback");
            if let Some(global) = global {
                assert_eq!(first.id,format!("{canonical}:1"));
                let mapped=provider::verified_episode_mapping(&first.id,1,1.0).await.unwrap().unwrap();
                assert_eq!(mapped.stream_id(),format!("tt5626028:{global}:1"));
            } else {
                assert_eq!(first.id,canonical);
                assert_eq!(first.duration,9300);
                assert_eq!(provider::verified_movie_identity(anime,&first.id,1,1.0).await.unwrap().imdb_id.as_deref(),Some("tt32820897"));
            }
            println!("{anime}: owner={canonical}, is_movie={is_movie}, released={}, outage={unavailable}",first.air_date);
        }
        assert!(provider::validate_episode_identity("anilist:21459","kitsu:13881:1").await.is_err());
    });
}
