use crate::models::{Anime, Episode, HomeFeeds, Season, StreamSource};
use regex::Regex;
use reqwest::Client;
use scraper::{Html, Selector};
use serde_json::Value;
use std::sync::{OnceLock,Mutex};
use std::collections::HashMap;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AniPT/0.2";
fn addon_timeout(base:&str)->std::time::Duration {
    let slow=reqwest::Url::parse(base).ok().and_then(|u|u.host_str().map(str::to_owned)).as_deref()==Some("streamio-hianime.onrender.com");
    std::time::Duration::from_secs(if slow {70}else{15})
}
fn media_bytes(bytes: &[u8], content_type: &str) -> bool {
    let text = String::from_utf8_lossy(bytes).trim_start().to_ascii_lowercase();
    if text.starts_with('<') || text.starts_with('{') { return false; }
    matches!(bytes.get(4..8), Some(b"ftyp" | b"styp" | b"moof")) || bytes.starts_with(&[0x1a,0x45,0xdf,0xa3])
        || (bytes.first() == Some(&0x47) && bytes.get(188) == Some(&0x47))
        || (content_type.starts_with("video/") && !bytes.is_empty())
}
// Bounded ranged reads, not a download: follow HLS to a real media segment.
pub async fn video_available(url: &str) -> bool {
    let Ok(client) = client() else { return false; };
    let Ok(mut target) = reqwest::Url::parse(url) else { return false; };
    for _ in 0..4 {
        if !["http","https"].contains(&target.scheme()) { return false; }
        let Ok(mut response) = client.get(target.clone()).timeout(std::time::Duration::from_secs(4)).header("Range","bytes=0-8191").send().await else { return false; };
        if !response.status().is_success() { return false; }
        target = response.url().clone();
        let content_type = response.headers().get("content-type").and_then(|v|v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
        let mut bytes = Vec::new();
        while bytes.len()<8192 {
            match response.chunk().await { Ok(Some(chunk)) => { let count=(8192-bytes.len()).min(chunk.len()); bytes.extend_from_slice(&chunk[..count]); }, Ok(None)=>break, Err(_)=>return false }
        }
        let text = String::from_utf8_lossy(&bytes);
        if text.trim_start().starts_with("#EXTM3U") {
            let Some(next) = text.lines().map(str::trim).find(|line| !line.is_empty()&&!line.starts_with('#')) else { return false; };
            let Ok(next) = target.join(next) else { return false; }; target=next;
        } else { return media_bytes(&bytes,&content_type); }
    }
    false
}

// Providers can return HLS behind an extensionless redirect URL. A bounded GET
// is necessary here: several of these CDNs reject HEAD with 405.
async fn hls_response(url:&str)->bool {
    let Ok(http)=client() else {return false;};
    let Ok(mut response)=http.get(url).timeout(std::time::Duration::from_secs(4)).header("Range","bytes=0-1023").send().await else {return false;};
    if !response.status().is_success(){return false;}
    let mime=response.headers().get("content-type").and_then(|v|v.to_str().ok()).unwrap_or("").split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    if matches!(mime.as_str(),"application/vnd.apple.mpegurl"|"application/x-mpegurl"|"audio/mpegurl"|"audio/x-mpegurl"){return true;}
    match response.chunk().await {Ok(Some(chunk))=>String::from_utf8_lossy(&chunk[..chunk.len().min(1024)]).trim_start().starts_with("#EXTM3U"),_=>false}
}

#[cfg(test)]
mod availability_tests {
    use super::*;
    #[test]
    fn metadata_without_streams_resolves_episode_before_video_lookup(){
        use std::{io::{Read,Write},net::TcpListener};
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let base=format!("http://{}",listener.local_addr().unwrap());
        let server=std::thread::spawn(move||{
            for step in 0..3 {
                let (mut socket,_)=listener.accept().unwrap();
                socket.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
                let mut request=[0;4096];let count=socket.read(&mut request).unwrap();
                let request=String::from_utf8_lossy(&request[..count]);
                let body=match step {
                    0=>{assert!(request.starts_with("GET /meta/anime/"));serde_json::json!({"meta":{"id":"kitsu:999","videos":[{"id":"kitsu:999:1","episode":1,"season":1,"title":"Episode one"}]}})},
                    1=>{assert!(request.starts_with("GET /stream/anime/"));serde_json::json!({"streams":[{"name":"Test source","title":"Legendado 1080p","url":"https://example.test/video.mp4"},{"name":"Torrent test","title":"Dublado 720p","infoHash":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","fileIdx":2}]})},
                    _=>{assert!(request.starts_with("GET /stream/anime/"));serde_json::json!({"streams":[]})}
                }.to_string();
                write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
            }
        });
        tauri::async_runtime::block_on(async {
            let provider=format!("addon:{base}|anime");
            let episodes=episodes("kitsu:999",1,&provider).await.unwrap();
            assert_eq!(episodes.len(),1);assert_eq!(episodes[0].id,"kitsu:999:1");
            let sources=streams(&episodes[0].id,"legendado",&provider).await.unwrap();
            assert_eq!(sources.len(),2);assert_eq!(sources[0].format,"MP4");
            assert_eq!(sources[1].format,"Torrent");assert_eq!(sources[1].torrent_file_index,Some(2));
            assert!(streams("kitsu:999:2","legendado",&provider).await.unwrap().is_empty());
        });
        server.join().unwrap();
    }
    #[test]
    fn manifests_distinguish_metadata_ids_types_and_streams(){
        let catalog=serde_json::json!({"resources":["catalog","meta"],"types":["anime"]});
        assert!(manifest_episode_support(&catalog,"anime","kitsu:46231:1").unwrap_err().contains("Somente catálogo"));
        let imdb=serde_json::json!({"resources":["stream"],"types":["series"],"idPrefixes":["tt"]});
        assert!(manifest_episode_support(&imdb,"series","kitsu:46231:1").unwrap_err().contains("tt"));
        assert_eq!(manifest_episode_support(&imdb,"series","tt21209876:1:1"),Ok(true));
        let kitsu=serde_json::json!({"resources":[{"name":"stream","types":["series"],"idPrefixes":["kitsu"]}]});
        assert_eq!(manifest_episode_support(&kitsu,"anime","kitsu:46231:1"),Ok(false));
        assert_eq!(manifest_episode_support(&kitsu,"series","kitsu:46231:1"),Ok(true));
    }
    #[test]
    fn rate_limit_videos_are_not_episodes() {
        assert!(stream_notice(&serde_json::json!({"name":"FenixFlix 1080p","title":"Aguarde 5 Minutos\nMuitas requisições (Banned)","url":"https://example.test/warning.mp4"})));
        assert!(!stream_notice(&serde_json::json!({"name":"Fonte 1080p","title":"Episódio 1 · Legendado","url":"https://example.test/episode.mp4"})));
    }
    #[test]
    fn season_ids_are_exact_and_never_merged_by_series_title() {
        let season_one=serde_json::json!({"data":[{"attributes":{"externalSite":"anilist/anime","externalId":"16498"}},{"attributes":{"externalSite":"myanimelist/anime","externalId":"16498"}}]});
        let season_two=serde_json::json!({"data":[{"attributes":{"externalSite":"anilist/anime","externalId":"20958"}}]});
        assert_eq!(mapped_id(&season_one,"anilist/anime"),Some("16498".into()));
        assert_ne!(mapped_id(&season_two,"anilist/anime"),Some("16498".into()));
        assert_eq!(mapped_id(&season_two,"myanimelist/anime"),None);
    }
    #[test]
    #[ignore = "live authoritative Kitsu mappings; run explicitly"]
    fn live_season_mapping_accepts_correct_season_and_rejects_other() {
        tauri::async_runtime::block_on(async {
            assert!(validate_season_mapping("anilist:16498","kitsu:7442").await.is_ok());
            assert!(validate_season_mapping("anilist:20958","kitsu:7442").await.is_err());
            assert!(validate_episode_identity("anilist:16498","kitsu:8671:1").await.is_err());
        });
    }
    #[test]
    #[ignore = "live addon metadata; run explicitly"]
    fn live_episode_metadata_resolves_reported_anime_and_solo_leveling(){
        tauri::async_runtime::block_on(async {
            for (anime_id,canonical) in [("anilist:213068","kitsu:50991"),("anilist:151807","kitsu:46231")] {
                let result=episodes(anime_id,1,"addon:https://anime-kitsu.strem.fun|anime").await.unwrap();
                assert!(result.iter().any(|episode|episode.number==1.0&&episode.id==format!("{canonical}:1")));
                assert!(result.iter().all(|episode|episode.anime_id==anime_id&&episode.season==1));
            }
        });
    }
    #[test]
    #[ignore = "live source; set ANIBR_TEST_ADDON and run explicitly"]
    fn live_black_clover_sequel_uses_verified_series_coordinates() {
        tauri::async_runtime::block_on(async {
            let base=std::env::var("ANIBR_TEST_ADDON").expect("Defina ANIBR_TEST_ADDON para testar uma fonte instalada");
            validate_episode_identity("anilist:195604","kitsu:50024:1").await.unwrap();
            let identity=stream_season_identity("anilist:195604").await.unwrap();
            let mapping=mapped_imdb_episode("kitsu:50024:1").await;
            let query=source_episode_query(&base,"anime","kitsu:50024:1",&mapping,identity.as_ref()).await.unwrap();
            assert_eq!(query.episode_id,"tt7441658:2:1");
            assert_eq!(query.kind,"series");
            let mut current=streams(&query.episode_id,"legendado",&format!("addon:{base}|{}",query.kind)).await.unwrap();
            let before=current.len();
            let rejected=crate::stream_identity::filter_mapped_streams(&mut current,query.mapped.as_ref().unwrap());
            assert!(!current.is_empty(),"A fonte não forneceu opções com temporada e episódio confirmados");
            assert!(current[0].is_hls,"A playlist sem extensão deve chegar ao player como HLS");
            assert!(video_available(&current[0].url).await,"A opção resolvida não retornou mídia");
            // Optional local evidence for a manual decoded-frame check; never log URLs.
            if let Ok(path)=std::env::var("ANIBR_TEST_MEDIA_OUTPUT") {
                std::fs::write(path,serde_json::to_vec(&current).unwrap()).unwrap();
            }
            println!("Consulta confirmada T02 EP01: {before} recebidas, {rejected} descartadas, {} preservadas; mídia acessível",current.len());
        });
    }
    #[test]
    fn unconfigured_addons_are_reported_before_being_registered_or_queried() {
        let manifest=serde_json::json!({"resources":[],"behaviorHints":{"configurationRequired":true}});
        assert!(configured_manifest(&manifest).unwrap_err().contains("URL completa"));
        assert!(manifest_episode_support(&manifest,"series","tt7441658:2:1").unwrap_err().contains("configuração"));
        assert!(configured_manifest(&serde_json::json!({"resources":["stream"]})).is_ok());
        assert!(uses_explicit_season_ids("https://stremio-br-anime.onrender.com/private-config"));
        assert!(!uses_explicit_season_ids("https://stremio-br-anime.onrender.com.example.test/private-config"));
    }
    #[test]
    #[ignore = "live Nyaa source; set ANIBR_TEST_NYAA and run explicitly"]
    fn live_nyaa_uses_verified_sequel_episode_and_returns_torrents() {
        tauri::async_runtime::block_on(async {
            let base=std::env::var("ANIBR_TEST_NYAA").expect("Defina ANIBR_TEST_NYAA com a fonte configurada");
            validate_episode_identity("anilist:195604","kitsu:50024:1").await.unwrap();
            let identity=stream_season_identity("anilist:195604").await.unwrap();
            let mapping=mapped_imdb_episode("kitsu:50024:1").await;
            let query=source_episode_query(&base,"anime","kitsu:50024:1",&mapping,identity.as_ref()).await.unwrap();
            assert_eq!(query.episode_id,"tt7441658:2:1");assert_eq!(query.kind,"series");
            let mut current=streams(&query.episode_id,"legendado",&format!("addon:{base}|{}",query.kind)).await.unwrap();
            let before=current.len();let rejected=crate::stream_identity::filter_nyaa_streams(&mut current,query.mapped.as_ref().unwrap(),identity.as_ref());
            assert!(!current.is_empty());assert!(current.iter().all(|s|s.format=="Torrent"&&s.url.starts_with("magnet:?xt=urn:btih:")));
            println!("Nyaa T02 EP01: {before} torrents recebidos, {rejected} sem coordenadas confirmadas descartados; {} preservados. Reprodução P2P não testada.",current.len());
        });
    }
    #[test]
    #[ignore = "live Nyaa source; set ANIBR_TEST_NYAA and run explicitly"]
    fn live_nyaa_aot_first_episode_retains_batches_for_file_confirmation() {
        tauri::async_runtime::block_on(async {
            let base=std::env::var("ANIBR_TEST_NYAA").expect("Defina ANIBR_TEST_NYAA");
            validate_episode_identity("anilist:16498","kitsu:7442:1").await.unwrap();
            let identity=stream_season_identity("anilist:16498").await.unwrap();
            let mapping=mapped_imdb_episode("kitsu:7442:1").await;
            let query=source_episode_query(&base,"anime","kitsu:7442:1",&mapping,identity.as_ref()).await.unwrap();
            assert_eq!(query.episode_id,"tt2560140:1:1");
            let mut current=streams(&query.episode_id,"legendado",&format!("addon:{base}|{}",query.kind)).await.unwrap();
            let before=current.len();let rejected=crate::stream_identity::filter_nyaa_streams(&mut current,query.mapped.as_ref().unwrap(),identity.as_ref());
            assert!(!current.is_empty());assert!(current.iter().any(|s|s.requires_file_selection));
            assert!(current.iter().all(|s|!s.requires_file_selection||s.torrent_file_index.is_none()));
            assert!(current.iter().all(|s|!s.quality.contains("Final Season")&&!s.quality.contains("Kyojin OAD")));
            println!("Attack on Titan T1 EP1: {before} opções, {rejected} conflitantes descartadas, {} pacotes para confirmação do arquivo. Nenhuma reprodução P2P afirmada.",current.len());
        });
    }
    #[test]
    fn seed_count_is_reported_data_and_not_file_size_or_resolution() {
        assert_eq!(stream_seeders(&serde_json::json!({}),"Title 2160p\n👥 1,204 💾 1.6 GB"),Some(1204));
        assert_eq!(stream_seeders(&serde_json::json!({}),"Seeders: 82"),Some(82));
        assert_eq!(stream_seeders(&serde_json::json!({"seeders":0}),"👥 82"),Some(0));
        assert_eq!(stream_seeders(&serde_json::json!({}),"1080p · 63.7 GB"),None);
    }
    #[test]
    fn hianime_waits_for_documented_delay_without_changing_other_addons() {
        assert_eq!(addon_timeout("https://streamio-hianime.onrender.com"),std::time::Duration::from_secs(70));
        assert_eq!(addon_timeout("https://streamio-hianime.onrender.com.example.test"),std::time::Duration::from_secs(15));
        assert_eq!(addon_timeout("https://example.test"),std::time::Duration::from_secs(15));
    }
    #[test]
    fn native_catalog_health_distinguishes_empty_invalid_and_nonempty_without_claiming_playback() {
        assert!(native_catalog_report(&serde_json::json!({"metas":[]})).contains("respondeu vazio"));
        assert!(native_catalog_report(&serde_json::json!({"error":"offline"})).contains("inválida"));
        assert!(native_catalog_report(&serde_json::json!({"metas":[{"id":"hianime:fixture"}]})).contains("não comprova reprodução"));
    }
    #[test]
    fn canonical_alternative_requires_verified_equal_first_part_coordinates() {
        let first=crate::stream_identity::SeasonIdentity::from_media(&serde_json::json!({"title":{"romaji":"Boku no Hero Academia"}})).unwrap();
        let sequel=crate::stream_identity::SeasonIdentity::from_media(&serde_json::json!({"title":{"romaji":"Boku no Hero Academia 3rd Season"},"relations":{"edges":[{"relationType":"PREQUEL"}]}})).unwrap();
        let mut mapped=crate::episode_ids::ImdbEpisode{series_id:"tt5626028".into(),season:1,episode:1,canonical_season:1,canonical_episode:1};
        assert!(equivalent_first_part(&mapped,Some(&first)));
        assert!(!equivalent_first_part(&mapped,Some(&sequel)));
        assert!(!equivalent_first_part(&mapped,None));
        mapped.season=3;
        assert!(!equivalent_first_part(&mapped,Some(&first)));
        mapped.season=1; mapped.episode=39;
        assert!(!equivalent_first_part(&mapped,Some(&first)));
    }
    #[test]
    fn first_season_fenix_also_requires_verified_imdb_coordinates() {
        let identity=crate::stream_identity::SeasonIdentity::from_media(&serde_json::json!({"title":{"english":"My Hero Academia","romaji":"Boku no Hero Academia"}})).unwrap();
        tauri::async_runtime::block_on(async {
            for mapping in [Ok(None),Err("offline".into())] {
                let result=source_episode_query("https://fenixflix.fenixhub.online","anime","kitsu:11469:1",&mapping,Some(&identity)).await;
                assert!(result.err().unwrap().contains("ambígua descartada"));
            }
        });
    }
    #[test]
    #[ignore = "live public Fenix source; run explicitly"]
    fn live_boku_first_and_third_parts_keep_their_verified_episode_ids() {
        tauri::async_runtime::block_on(async {
            let base="https://fenixflix.fenixhub.online";
            for (anime,global) in [("anilist:21459",1),("anilist:100166",3)] {
                let episodes=episodes(anime,1,"addon:https://anime-kitsu.strem.fun|anime").await.unwrap();
                let canonical=episodes.iter().find(|episode|episode.number==1.0).expect("Episódio1 ausente").id.as_str();
                validate_episode_identity(anime,canonical).await.unwrap();
                let identity=stream_season_identity(anime).await.unwrap();
                let mapping=verified_episode_mapping(canonical,1,1.0).await;
                let query=source_episode_query(base,"anime",canonical,&mapping,identity.as_ref()).await.unwrap();
                assert_eq!(query.episode_id,format!("tt5626028:{global}:1"));
                assert_eq!(query.kind,"series");
                let (options,rejected)=resolve_addon_episode(base,"anime",canonical,&mapping,identity.as_ref(),1,1.0).await.unwrap();
                println!("Boku T{global} EP1: {rejected} respostas contraditórias descartadas");
                assert!(!options.is_empty(),"A fonte não confirmou coordenadas da parte solicitada");
                assert!(video_available(&options[0].url).await,"Mídia indisponível");
                if let Ok(directory)=std::env::var("ANIBR_TEST_MEDIA_DIRECTORY") {
                    std::fs::create_dir_all(&directory).unwrap();
                    std::fs::write(std::path::Path::new(&directory).join(format!("boku-s{global}-resolved.json")),serde_json::to_vec(&options).unwrap()).unwrap();
                }
                println!("Boku T{global} EP1: identificadores confirmados, {} opções, primeira mídia acessível",options.len());
            }
        });
    }
    #[test]
    fn sequel_conversion_never_falls_back_on_mapping_failure() {
        assert!(uses_explicit_season_ids("https://fenixflix.fenixhub.online/config"));
        assert!(!uses_explicit_season_ids("https://fenixflix.fenixhub.online.example.test/config"));
        let identity=crate::stream_identity::SeasonIdentity::from_media(&serde_json::json!({"title":{"english":"Sequel"},"relations":{"edges":[{"relationType":"PREQUEL"}]}})).unwrap();
        tauri::async_runtime::block_on(async {
            for mapping in [Ok(None),Err("offline".into())] {
                // No network needed: reject before manifest/stream lookup.
                let result=source_episode_query("https://fenixflix.fenixhub.online","anime","kitsu:50024:1",&mapping,Some(&identity)).await;
                assert!(result.err().unwrap().contains("ambígua descartada"));
            }
        });
    }
    #[test]
    fn extensionless_hls_uses_get_and_recognizes_the_body_without_a_mime() {
        use std::{io::{Read,Write},net::TcpListener};
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let base=format!("http://{}",listener.local_addr().unwrap());
        let server=std::thread::spawn(move||{
            for i in 0..3 {
                let (mut socket,_)=listener.accept().unwrap();
                socket.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
                let mut request=[0;4096];let n=socket.read(&mut request).unwrap();
                assert!(String::from_utf8_lossy(&request[..n]).starts_with("GET /play"));
                let (mime,body)=match i {0=>("application/vnd.apple.mpegurl","#EXTM3U\nsegment.ts"),1=>("application/octet-stream","#EXTM3U\nsegment.ts"),_=>("text/html","<!doctype html>offline")};
                write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        tauri::async_runtime::block_on(async {assert!(hls_response(&format!("{base}/play")).await);assert!(hls_response(&format!("{base}/play")).await);assert!(!hls_response(&format!("{base}/play")).await);});
        server.join().unwrap();
    }
    #[test]
    fn rejects_error_documents_even_with_video_content_type() {
        assert!(!media_bytes(b"<!doctype html><h1>Offline</h1>","video/mp4"));
        assert!(!media_bytes(b"{\"error\":\"not found\"}","video/mp4"));
        assert!(!media_bytes(b"","video/mp4"));
    }
    #[test]
    fn accepts_media_signatures_without_inventing_quality_or_codec() {
        assert!(media_bytes(b"\0\0\0\x18ftypisom","application/octet-stream"));
        assert!(media_bytes(b"\0\0\0\x18stypmsdh","application/octet-stream"));
        assert!(media_bytes(&[0x1a,0x45,0xdf,0xa3],"application/octet-stream"));
        assert!(!media_bytes(b"Not found","text/plain"));
    }
    #[test]
    fn follows_hls_to_media_and_rejects_http_errors() {
        use std::{io::{Read,Write},net::TcpListener};
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let base=format!("http://{}",listener.local_addr().unwrap());
        let server=std::thread::spawn(move||{
            for _ in 0..4 {
                let (mut socket,_)=listener.accept().unwrap();
                socket.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
                let mut request=[0;4096];let count=socket.read(&mut request).unwrap();
                let request=String::from_utf8_lossy(&request[..count]);
                let (status,mime,body)=if request.starts_with("GET /playlist") {
                    ("200 OK","application/vnd.apple.mpegurl",b"#EXTM3U\n#EXTINF:6,\nsegment.ts\n".to_vec())
                } else if request.starts_with("GET /segment") {
                    let mut bytes=vec![0;376];bytes[0]=0x47;bytes[188]=0x47;
                    ("206 Partial Content","video/mp2t",bytes)
                } else if request.starts_with("GET /missing") {
                    ("404 Not Found","text/plain",b"Not found".to_vec())
                } else { ("200 OK","video/mp4",b"<html>Blocked</html>".to_vec()) };
                write!(socket,"HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).unwrap();
                socket.write_all(&body).unwrap();
            }
        });
        tauri::async_runtime::block_on(async {
            assert!(video_available(&format!("{base}/playlist.m3u8")).await);
            assert!(!video_available(&format!("{base}/missing.mp4")).await);
            assert!(!video_available(&format!("{base}/html.mp4")).await);
        });
        server.join().unwrap();
    }
}
fn client() -> Result<Client, String> {
    static HTTP:OnceLock<Client>=OnceLock::new();
    if let Some(http)=HTTP.get(){return Ok(http.clone());}
    let http=Client::builder()
        .user_agent(UA)
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let _=HTTP.set(http.clone());Ok(http)
}
fn slug(href: &str, marker: &str) -> String {
    href.split(marker)
        .nth(1)
        .unwrap_or(href)
        .split(['/', '?'])
        .find(|s| !s.is_empty())
        .unwrap_or("")
        .to_string()
}
fn text(el: scraper::ElementRef<'_>) -> String {
    el.text().collect::<Vec<_>>().join(" ").trim().to_string()
}

async fn search_one(query: &str, provider: &str) -> Result<Vec<Anime>, String> {
    let (url, marker) = match provider {
        "goyabu" => (
            format!("https://goyabu.to/?s={}", urlencoding::encode(query)),
            "/anime/",
        ),
        _ => (
            format!(
                "https://animefire.io/pesquisar/{}",
                urlencoding::encode(&query.to_lowercase().replace(' ', "-"))
            ),
            "/animes/",
        ),
    };
    let body = client()?
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let doc = Html::parse_document(&body);
    let a = Selector::parse("a[href]").unwrap();
    let img = Selector::parse("img").unwrap();
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for el in doc.select(&a) {
        let href = el.value().attr("href").unwrap_or("");
        if !href.contains(marker) {
            continue;
        }
        let id = slug(href, marker);
        if id.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        let title = el
            .value()
            .attr("title")
            .map(str::to_string)
            .unwrap_or_else(|| text(el));
        if title.trim().is_empty() || title.len() > 180 {
            continue;
        }
        let cover = el
            .select(&img)
            .next()
            .and_then(|x| x.value().attr("data-src").or_else(|| x.value().attr("src")))
            .unwrap_or("")
            .to_string();
        out.push(Anime {
            id,
            title,
            title_ptbr: String::new(),
            cover_url: cover,
            banner_url: String::new(),
            synopsis: String::new(),
            genres: vec![],
            status: "Em andamento".into(),
            format: String::new(),
            total_episodes: 0,
            year: 0,
            provider: provider.into(),
            available_languages: vec!["dublado".into(), "legendado".into()],
            latest_episode: 0.0,
            aired_at: 0,
            confirmed_release: false,
            rating: 0.0,
        });
    }
    Ok(out)
}
async fn search_addon(base: &str, query: &str) -> Result<Vec<Anime>, String> {
    let root=base.trim_end_matches('/');
    let manifest:Value=client()?.get(format!("{root}/manifest.json")).send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().await.map_err(|e|e.to_string())?;
    let catalogs=manifest.get("catalogs").and_then(Value::as_array).ok_or("Addon sem catálogos")?;
    let mut out=Vec::new();
    for catalog in catalogs.iter().take(if query.is_empty(){3}else{catalogs.len()}) {
        let supports_search=catalog.get("extra").and_then(Value::as_array).map(|e|e.iter().any(|x|x.get("name").and_then(Value::as_str)==Some("search"))).unwrap_or(false);
        if (!query.is_empty() && !supports_search) || (query.is_empty() && supports_search) { continue; }
        let kind=catalog.get("type").and_then(Value::as_str).unwrap_or("series");
        let id=catalog.get("id").and_then(Value::as_str).unwrap_or("top");
        let url=if query.is_empty(){format!("{root}/catalog/{kind}/{id}.json")}else{format!("{root}/catalog/{kind}/{id}/search={}.json",urlencoding::encode(query))};
        let Ok(response)=client()?.get(url).timeout(addon_timeout(base)).send().await else {continue}; let Ok(response)=response.error_for_status() else {continue}; let Ok(json)=response.json::<Value>().await else {continue};
        for m in json.get("metas").and_then(Value::as_array).into_iter().flatten() { out.push(Anime{id:m.get("id").and_then(Value::as_str).unwrap_or_default().into(),title:m.get("name").and_then(Value::as_str).unwrap_or("Sem título").into(),title_ptbr:String::new(),cover_url:m.get("poster").and_then(Value::as_str).unwrap_or_default().into(),banner_url:m.get("background").and_then(Value::as_str).unwrap_or_default().into(),synopsis:m.get("description").and_then(Value::as_str).unwrap_or_default().into(),genres:m.get("genres").and_then(Value::as_array).map(|a|a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default(),status:String::new(),format:if kind=="movie"{"MOVIE".into()}else{String::new()},total_episodes:0,year:m.get("releaseInfo").and_then(Value::as_str).and_then(|s|s.get(0..4)).and_then(|s|s.parse().ok()).unwrap_or(0),provider:format!("addon:{root}|{kind}"),available_languages:vec![],latest_episode:0.0,aired_at:0,confirmed_release:false,rating:0.0}); }
    }
    out.retain(|a|!a.id.is_empty()); Ok(out)
}

pub async fn recent_releases() -> Result<Vec<Anime>, String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs() as i64;
    let query = r#"query ($to:Int){Page(page:1,perPage:50){airingSchedules(airingAt_lesser:$to,sort:TIME_DESC){episode airingAt media{id format title{romaji english} description(asHtml:false) genres seasonYear averageScore isAdult coverImage{extraLarge large} bannerImage}}}}"#;
    let json = query_anilist(query,serde_json::json!({"to":now})).await?;
    let schedules = json.pointer("/Page/airingSchedules").and_then(Value::as_array).ok_or("AniList não retornou a agenda")?;
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in schedules {
        let Some(media) = item.get("media") else { continue };
        if media.get("isAdult").and_then(Value::as_bool).unwrap_or(false) { continue; }
        let id = media.get("id").and_then(Value::as_i64).unwrap_or_default();
        let episode = item.get("episode").and_then(Value::as_f64).unwrap_or_default();
        if id == 0 || episode == 0.0 || !seen.insert((id, episode as i64)) { continue; }
        let title = media.pointer("/title/english").and_then(Value::as_str)
            .or_else(|| media.pointer("/title/romaji").and_then(Value::as_str)).unwrap_or("Sem título");
        out.push(Anime {
            id: format!("anilist:{id}"), title: title.into(), title_ptbr: String::new(),
            cover_url: media.pointer("/coverImage/extraLarge").and_then(Value::as_str).or_else(||media.pointer("/coverImage/large").and_then(Value::as_str)).unwrap_or_default().into(),
            banner_url: media.get("bannerImage").and_then(Value::as_str).unwrap_or_default().into(),
            synopsis: media.get("description").and_then(Value::as_str).unwrap_or_default().into(),
            genres: media.get("genres").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default(),
            status: "Lançamento confirmado".into(), format: media.get("format").and_then(Value::as_str).unwrap_or_default().into(), total_episodes: 0,
            year: media.get("seasonYear").and_then(Value::as_i64).unwrap_or_default(),
            provider: "addon:https://anime-kitsu.strem.fun|anime".into(),
            available_languages: vec!["Aguardando fonte".into()], latest_episode: episode,
            aired_at: item.get("airingAt").and_then(Value::as_i64).unwrap_or_default(), confirmed_release: true,
            rating: media.get("averageScore").and_then(Value::as_f64).unwrap_or_default() / 10.0,
        });
    }
    Ok(out)
}

fn anilist_media(media: &Value) -> Option<Anime> {
    if media.get("isAdult").and_then(Value::as_bool).unwrap_or(false) { return None; }
    let id = media.get("id").and_then(Value::as_i64)?;
    let title = media.pointer("/title/english").and_then(Value::as_str)
        .or_else(|| media.pointer("/title/romaji").and_then(Value::as_str)).unwrap_or("Sem título");
    let raw_description = media.get("description").and_then(Value::as_str).unwrap_or_default();
    let synopsis = Html::parse_fragment(raw_description).root_element().text().collect::<Vec<_>>().join(" ");
    Some(Anime {
        id: format!("anilist:{id}"), title: title.into(), title_ptbr: String::new(),
        cover_url: media.pointer("/coverImage/extraLarge").and_then(Value::as_str).or_else(||media.pointer("/coverImage/large").and_then(Value::as_str)).unwrap_or_default().into(),
        banner_url: media.get("bannerImage").and_then(Value::as_str).unwrap_or_default().into(), synopsis,
        genres: media.get("genres").and_then(Value::as_array).map(|a|a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default(),
        status: media.get("status").and_then(Value::as_str).unwrap_or_default().into(),
        format: media.get("format").and_then(Value::as_str).unwrap_or_default().into(), total_episodes: media.get("episodes").and_then(Value::as_i64).unwrap_or_default(),
        year: media.get("seasonYear").and_then(Value::as_i64).unwrap_or_default(),
        provider: "addon:https://anime-kitsu.strem.fun|anime".into(), available_languages: vec![],
        latest_episode: 0.0, aired_at: 0, confirmed_release: false,
        rating: media.get("averageScore").and_then(Value::as_f64).unwrap_or_default() / 10.0,
    })
}

pub async fn query_anilist(query: &str, variables: Value) -> Result<Value, String> {
    crate::anilist_client::query(query, variables).await
}

pub async fn anilist_home() -> Result<HomeFeeds, String> {
    let fields = "id format title{english romaji} status seasonYear averageScore episodes description(asHtml:false) genres isAdult coverImage{extraLarge large} bannerImage";
    let query = format!("query {{ trending:Page(page:1,perPage:24){{media(type:ANIME,isAdult:false,sort:TRENDING_DESC){{{fields}}}}} popular:Page(page:1,perPage:24){{media(type:ANIME,isAdult:false,sort:POPULARITY_DESC){{{fields}}}}} recent:Page(page:1,perPage:24){{media(type:ANIME,isAdult:false,sort:ID_DESC){{{fields}}}}} }}");
    let json=query_anilist(&query,serde_json::json!({})).await?;
    let parse = |path:&str| json.pointer(path).and_then(Value::as_array).into_iter().flatten().filter_map(anilist_media).collect::<Vec<_>>();
    Ok(HomeFeeds { trending:parse("/trending/media"), popular:parse("/popular/media"), recent:parse("/recent/media") })
}
pub async fn search(query: &str, provider: &str, addons: &[String]) -> Result<Vec<Anime>, String> {
    if provider == "multi" || provider == "all" {
        let mut out = search_one(query, "animefire").await.unwrap_or_default();
        out.extend(search_one(query, "goyabu").await.unwrap_or_default());
        for addon in addons { out.extend(search_addon(addon,query).await.unwrap_or_default()); }
        Ok(out)
    } else if let Some(base)=provider.strip_prefix("addon:") {
        search_addon(base,query).await
    } else {
        search_one(query, provider).await
    }
}
async fn fetch(url: &str) -> Result<String, String> {
    client()?
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())
}
/// Native-ID addons cannot be tested by sending an unrelated Kitsu ID.
/// Probe a manifest-declared catalog and report its state separately from playback.
pub async fn native_catalog_status(base:&str,manifest:&Value)->Option<String> {
    if !manifest.get("idPrefixes").and_then(Value::as_array).map(|p|p.iter().any(|v|v.as_str()==Some("hianime:"))).unwrap_or(false){return None;}
    let catalog=manifest.get("catalogs")?.as_array()?.iter().find(|c|!c.get("extra").and_then(Value::as_array).into_iter().flatten().any(|e|e.get("isRequired").and_then(Value::as_bool)==Some(true)))?;
    let kind=catalog.get("type")?.as_str()?;let id=catalog.get("id")?.as_str()?;
    let url=format!("{}/catalog/{}/{}.json",base.trim_end_matches('/'),urlencoding::encode(kind),urlencoding::encode(id));
    let status=match client().ok()?.get(url).timeout(addon_timeout(base)).send().await {
        Ok(response) if response.status().is_success()=>match response.json::<Value>().await {
            Ok(value)=>native_catalog_report(&value),
            Err(_)=>"O catálogo não retornou JSON válido; reprodução não confirmada.".into(),
        },
        _=>"Manifesto acessível, mas o catálogo não pôde ser consultado; reprodução não confirmada.".into(),
    };
    Some(status)
}
fn native_catalog_report(value:&Value)->String {
    match value.get("metas").and_then(Value::as_array) {
        Some(items) if items.is_empty()=>"O catálogo desta fonte respondeu vazio. Ela exige IDs HiAnime; não há conversão de temporada/episódio confirmada para o catálogo AniList. Reprodução indisponível por esta fonte.".into(),
        Some(items)=>format!("Catálogo respondeu com {} obras. Esta fonte exige IDs HiAnime; a conversão de temporada/episódio do AniList ainda não está confirmada. A resposta do catálogo não comprova reprodução.",items.len()),
        None=>"Resposta de catálogo inválida: falta a lista metas; reprodução não confirmada.".into(),
    }
}

pub fn configured_manifest(manifest:&Value)->Result<(),String> {
    if manifest.pointer("/behaviorHints/configurationRequired").and_then(Value::as_bool)==Some(true) {
        return Err("Esta fonte precisa de configuração. Abra a página de configuração do addon e copie a URL completa de instalação gerada, incluindo o trecho antes de /manifest.json.".into());
    }
    Ok(())
}
pub async fn episode_support(base: &str, kind: &str, episode_id: &str) -> Result<bool,String> {
    // An opaque scraper ID is meaningful only to its original provider.
    let bare_movie_imdb=kind=="movie"&&episode_id.strip_prefix("tt").map(|id|!id.is_empty()&&id.bytes().all(|byte|byte.is_ascii_digit())).unwrap_or(false);
    if !episode_id.contains(':')&&!bare_movie_imdb { return Err("ID de episódio não verificável".into()); }
    let http=client()?;
    static MANIFESTS:OnceLock<Mutex<HashMap<String,(std::time::Instant,Value)>>>=OnceLock::new();
    let cache=MANIFESTS.get_or_init(||Mutex::new(HashMap::new()));
    let existing=cache.lock().ok().and_then(|items|items.get(base).filter(|(time,_)|time.elapsed().as_secs()<300).map(|(_,value)|value.clone()));
    let manifest=if let Some(value)=existing {value} else {
        let response=http.get(format!("{}/manifest.json",base.trim_end_matches('/'))).send().await.map_err(|_|"Manifesto indisponível: erro de rede ou timeout")?;
        if !response.status().is_success(){return Err(format!("Manifesto indisponível: HTTP {}",response.status().as_u16()));}
        let manifest=response.json::<Value>().await.map_err(|_|"Manifesto inválido: não retornou JSON")?;
        if let Ok(mut items)=cache.lock(){items.insert(base.to_string(),(std::time::Instant::now(),manifest.clone()));}
        manifest
    };
    manifest_episode_support(&manifest,kind,episode_id)
}
fn manifest_episode_support(manifest:&Value,kind:&str,episode_id:&str)->Result<bool,String>{
    configured_manifest(manifest)?;
    let resources=manifest.get("resources").and_then(Value::as_array).ok_or("Manifesto sem recursos")?;
    let is_stream=|resource:&Value|resource.as_str()==Some("stream")||resource.get("name").and_then(Value::as_str)==Some("stream");
    if !resources.iter().any(is_stream){return Err("Somente catálogo/metadados; esta fonte não fornece vídeos".into());}
    let accepts_prefix=|value:&Value| value.get("idPrefixes").and_then(Value::as_array)
        .map(|prefixes|prefixes.iter().filter_map(Value::as_str).any(|prefix|episode_id.starts_with(prefix)))
        .unwrap_or(true);
    let correct_prefix=resources.iter().filter(|r|is_stream(r)).any(|r|accepts_prefix(r)&&accepts_prefix(manifest));
    if !correct_prefix {
        let prefixes=resources.iter().filter(|r|is_stream(r)).filter_map(|r|r.get("idPrefixes").or_else(||manifest.get("idPrefixes"))).filter_map(Value::as_array).flatten().filter_map(Value::as_str).collect::<Vec<_>>();
        return Err(format!("ID Kitsu incompatível; fonte exige {}. Sem conversão verificável de temporada/episódio",prefixes.join(", ")));
    }
    Ok(resources.iter().any(|resource| {
        let types=resource.get("types").or_else(||manifest.get("types"));
        let correct_type=types.and_then(Value::as_array).map(|items|items.iter().any(|value|value.as_str()==Some(kind))).unwrap_or(true);
        is_stream(resource)&&correct_type&&accepts_prefix(resource)&&accepts_prefix(manifest)
    }))
}
pub async fn seasons(anime_id: &str, _provider: &str) -> Result<Vec<Season>, String> {
    Ok(vec![Season {
        id: anime_id.into(),
        anime_id: anime_id.into(),
        number: 1,
        title: "1ª Temporada".into(),
        episode_count: 0,
    }])
}
pub async fn episodes(anime_id: &str, season: i64, provider: &str) -> Result<Vec<Episode>, String> {
    if let Some(spec)=provider.strip_prefix("addon:") {
        let (base,kind)=spec.rsplit_once('|').unwrap_or((spec,"series"));
        // The Kitsu addon's AniList alias can itself require the unavailable
        // AniList API. Resolve its explicit Kitsu mapping independently first.
        let canonical = if anime_id.starts_with("anilist:") && reqwest::Url::parse(base).ok().and_then(|url|url.host_str().map(str::to_owned)).as_deref()==Some("anime-kitsu.strem.fun") {
            crate::kitsu_identity::canonical_id(anime_id).await.ok()
        } else { None };
        let requested_id = canonical.as_deref().unwrap_or(anime_id);
        let url=format!("{}/meta/{}/{}.json",base.trim_end_matches('/'),kind,urlencoding::encode(requested_id));
        let response=client()?.get(url).timeout(addon_timeout(base)).send().await.map_err(|_|"Falha de rede ou timeout ao consultar metadados do anime")?;
        if !response.status().is_success(){return Err(format!("Falha ao consultar metadados: HTTP {}",response.status().as_u16()));}
        let json:Value=response.json().await.map_err(|_|"Resposta de metadados inválida: não retornou JSON")?;
        let meta=json.get("meta").ok_or("A fonte não encontrou este identificador de anime")?;
        let canonical_id=meta.get("id").and_then(Value::as_str).ok_or("Metadados sem identificador verificável")?;
        validate_season_mapping(anime_id,canonical_id).await?;
        let is_movie=meta.get("type").and_then(Value::as_str)==Some("movie");
        let videos=if is_movie{crate::movie_ids::videos(meta,canonical_id)?}else{crate::episode_ids::validate_metadata_episodes(meta,canonical_id)?};
        if !is_movie&&canonical_id.starts_with("kitsu:")&&videos.iter().any(|video|video.get("id").and_then(Value::as_str).map(|id|!id.starts_with(&format!("{canonical_id}:"))).unwrap_or(true)) {
            return Err("A fonte retornou episódios de outro identificador de anime".into());
        }
        let mut out=videos.into_iter().filter_map(|v|{let n=v.get("episode").and_then(Value::as_f64)?;let s=v.get("season").and_then(Value::as_i64).unwrap_or(1);if s!=season{return None}Some(Episode{id:v.get("id").and_then(Value::as_str).unwrap_or_default().into(),anime_id:anime_id.into(),season_id:format!("{anime_id}:{s}"),season:s,number:n,is_movie,title:v.get("title").and_then(Value::as_str).unwrap_or("Episódio").into(),duration:if is_movie{v.get("duration").and_then(Value::as_i64).unwrap_or(0)}else{0},air_date:v.get("released").and_then(Value::as_str).unwrap_or_default().into(),thumbnail:v.get("thumbnail").and_then(Value::as_str).unwrap_or_default().into()})}).collect::<Vec<_>>();out.sort_by(|a,b|a.number.total_cmp(&b.number));return Ok(out)
    }
    let url = if provider == "goyabu" {
        format!("https://goyabu.to/anime/{anime_id}")
    } else {
        format!("https://animefire.io/animes/{anime_id}")
    };
    let body = fetch(&url).await?;
    let mut out = Vec::new();
    if provider == "goyabu" {
        let re = Regex::new(r#"\{\s*\"id\"\s*:\s*(\d+).*?\"episodio\"\s*:\s*\"?(\d+(?:\.\d+)?)"#)
            .unwrap();
        for c in re.captures_iter(&body) {
            let n = c[2].parse().unwrap_or(1.0);
            out.push(Episode {
                id: format!("?p={}", &c[1]),
                anime_id: anime_id.into(),
                season_id: anime_id.into(),
                season,
                number: n,
                is_movie:false,
                title: format!("Episódio {n}"),
                duration: 0,
                air_date: String::new(),
                thumbnail: String::new(),
            });
        }
    } else {
        let doc = Html::parse_document(&body);
        let sel = Selector::parse("a[href]").unwrap();
        for a in doc.select(&sel) {
            let h = a.value().attr("href").unwrap_or("");
            let parts = h.trim_matches('/').split('/').collect::<Vec<_>>();
            if parts.len() == 3 && parts[0] == "animes" && parts[1] == anime_id {
                if let Ok(n) = parts[2].split('-').next().unwrap_or("").parse::<f64>() {
                    out.push(Episode {
                        id: parts.join("/"),
                        anime_id: anime_id.into(),
                        season_id: anime_id.into(),
                        season,
                        number: n,
                        is_movie:false,
                        title: format!("Episódio {n}"),
                        duration: 0,
                        air_date: String::new(),
                        thumbnail: String::new(),
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.number.total_cmp(&b.number));
    out.dedup_by(|a, b| a.id == b.id);
    Ok(out)
}

fn mapped_id(mappings:&Value,site:&str)->Option<String>{
    mappings.get("data")?.as_array()?.iter().find_map(|item|{
        let attrs=item.get("attributes")?;
        if attrs.get("externalSite")?.as_str()?!=site{return None;}
        attrs.get("externalId").and_then(|value|value.as_str().map(str::to_string).or_else(||value.as_i64().map(|id|id.to_string())))
    })
}
pub fn uses_nyaa_batches(base:&str)->bool {
    reqwest::Url::parse(base).ok().and_then(|url|url.host_str().map(str::to_owned)).as_deref()==Some("stremio-br-anime.onrender.com")
}
pub fn uses_explicit_season_ids(base:&str)->bool {
    reqwest::Url::parse(base).ok().and_then(|url|url.host_str().map(str::to_owned)).as_deref() .map(|host|matches!(host,"fenixflix.fenixhub.online"|"stremio-br-anime.onrender.com")).unwrap_or(false)
}
pub async fn mapped_imdb_episode(episode_id:&str)->Result<Option<crate::episode_ids::ImdbEpisode>,String>{
    let Some(meta)=canonical_episode_metadata(episode_id).await? else { return Ok(None); };
    crate::episode_ids::from_metadata(&meta,episode_id)
}
pub async fn verified_episode_mapping(episode_id:&str,season:i64,episode:f64)->Result<Option<crate::episode_ids::ImdbEpisode>,String>{
    crate::episode_ids::validate_requested_episode(episode_id,season,episode)?;
    let Some(meta)=canonical_episode_metadata(episode_id).await? else { return Ok(None); };
    crate::episode_ids::validate_requested_metadata(&meta,episode_id,season,episode)?;
    crate::episode_ids::from_metadata(&meta,episode_id)
}
async fn canonical_episode_metadata(episode_id:&str)->Result<Option<Value>,String>{
    let Some(rest)=episode_id.strip_prefix("kitsu:") else {return Ok(None);};
    let kitsu=rest.split(':').next().unwrap_or_default();
    let canonical=format!("kitsu:{kitsu}");
    if kitsu.is_empty()||!kitsu.chars().all(|c|c.is_ascii_digit()){return Err("Identificador Kitsu inválido para conversão de episódio".into());}
    static METADATA:OnceLock<Mutex<HashMap<String,(std::time::Instant,Value)>>>=OnceLock::new();
    let cache=METADATA.get_or_init(||Mutex::new(HashMap::new()));
    let existing=cache.lock().ok().and_then(|items|items.get(canonical.as_str()).filter(|(time,_)|time.elapsed().as_secs()<900).map(|(_,value)|value.clone()));
    let meta=if let Some(meta)=existing{meta}else{
        let response=client()?.get(format!("https://anime-kitsu.strem.fun/meta/anime/{}.json",urlencoding::encode(&canonical))).send().await.map_err(|_|"Não foi possível consultar a conversão de temporada/episódio")?;
        if !response.status().is_success(){return Err("Conversão de temporada/episódio indisponível".into());}
        let data:Value=response.json().await.map_err(|_|"Resposta de conversão inválida")?;
        let meta=data.get("meta").cloned().ok_or("A conversão não retornou metadados desta parte")?;
        if let Ok(mut items)=cache.lock(){items.insert(canonical.into(),(std::time::Instant::now(),meta.clone()));}meta
    };
    Ok(Some(meta))
}
pub async fn is_canonical_movie(episode_id:&str)->Result<bool,String>{
    Ok(canonical_episode_metadata(episode_id).await?.map(|meta|meta.get("type").and_then(Value::as_str)==Some("movie")).unwrap_or(false))
}

pub async fn verified_movie_identity(anime_id:&str,movie_id:&str,season:i64,episode:f64)->Result<crate::movie_ids::MovieIdentity,String>{
    let Some(meta)=canonical_episode_metadata(movie_id).await? else {return Err("Filme sem identificação Kitsu verificável".into());};
    let canonical=meta.get("id").and_then(Value::as_str).ok_or("Metadados do filme sem identificador")?;
    validate_season_mapping(anime_id,canonical).await?;
    if anime_id.starts_with("kitsu:")&&anime_id!=canonical{return Err("A identificação do filme pertence a outra obra".into());}
    crate::movie_ids::from_metadata(&meta,movie_id,season,episode)
}

pub async fn source_movie_query(base:&str,movie:&crate::movie_ids::MovieIdentity)->Result<(String,String),String>{
    if let Some(imdb)=movie.imdb_id.as_ref(){
        if matches!(episode_support(base,"movie",imdb).await,Ok(true)){return Ok((imdb.clone(),"movie".into()));}
    }
    let mut error=None;
    for kind in ["movie","anime"] {
        match episode_support(base,kind,&movie.canonical_id).await {
            Ok(true)=>return Ok((movie.canonical_id.clone(),kind.into())),
            Err(message)=>error=Some(message),_=>{}
        }
    }
    Err(error.unwrap_or("Esta fonte não aceita o identificador confirmado do filme".into()))
}

pub async fn resolve_addon_movie(base:&str,movie:&crate::movie_ids::MovieIdentity,identity:Option<&crate::stream_identity::SeasonIdentity>)->Result<(Vec<StreamSource>,usize),String>{
    let (id,kind)=source_movie_query(base,movie).await?;
    let mut options=streams(&id,"",&format!("addon:{base}|{kind}")).await?;
    let mut rejected=crate::stream_identity::filter_movie_streams(&mut options,identity);
    if let Some(expected) = movie.duration_seconds {
        let before = options.len();
        options = filter_movie_media(options, expected).await;
        rejected += before - options.len();
    }
    Ok((options,rejected))
}

/// A correct label cannot override contradictory media. Probe each direct
/// independently, with bounded concurrency, and preserve the addon order. This
/// is a veto of gross runtime mismatches, not a claim of audiovisual identity.
async fn filter_movie_media(options: Vec<StreamSource>, expected: u64) -> Vec<StreamSource> {
    let count = options.len();
    let mut pending = options.into_iter().enumerate();
    let mut jobs = tokio::task::JoinSet::new();
    let mut accepted = Vec::with_capacity(count);
    loop {
        while jobs.len() < 3 {
            let Some((index, source)) = pending.next() else { break; };
            jobs.spawn(async move {
                let duration = if source.format == "Torrent" { None }
                    else { crate::media_duration::probe(&source).await };
                let keep = duration.map(|actual| !crate::media_duration::contradicts(expected, actual)).unwrap_or(true);
                (index, source, keep)
            });
        }
        let Some(result) = jobs.join_next().await else { break; };
        if let Ok((index, source, true)) = result { accepted.push((index, source)); }
    }
    accepted.sort_by_key(|(index, _)| *index);
    accepted.into_iter().map(|(_, source)| source).collect()
}

pub struct SourceEpisodeQuery {
    pub episode_id:String,
    pub kind:String,
    pub mapped:Option<crate::episode_ids::ImdbEpisode>,
}
pub async fn source_episode_query(base:&str,preferred:&str,episode_id:&str,mapped:&Result<Option<crate::episode_ids::ImdbEpisode>,String>,_identity:Option<&crate::stream_identity::SeasonIdentity>)->Result<SourceEpisodeQuery,String>{
    let imdb_only=reqwest::Url::parse(base).ok().and_then(|url|url.host_str().map(str::to_owned)).as_deref()==Some("stremio-br-anime.onrender.com");
    let source=if imdb_only {"Nyaa Anime BR"} else {"Fenix"};
    if uses_explicit_season_ids(base){
        let converted=mapped.as_ref().map_err(|_|format!("{source}: conversão de temporada indisponível; consulta ambígua descartada"))?.as_ref().ok_or_else(||format!("{source}: a temporada não tem conversão de episódio confirmada; consulta ambígua descartada"))?;
        let id=converted.stream_id();
        if !episode_support(base,"series",&id).await?{return Err(format!("{source} não aceita o identificador confirmado desta temporada"));}
        return Ok(SourceEpisodeQuery{episode_id:id,kind:"series".into(),mapped:Some(converted.clone())});
    }
    if let Ok(Some(converted)) = mapped {
        let id=converted.stream_id();
        if matches!(episode_support(base,"series",&id).await,Ok(true)) {
            return Ok(SourceEpisodeQuery{episode_id:id,kind:"series".into(),mapped:Some(converted.clone())});
        }
    }
    let support=episode_support(base,preferred,episode_id).await;
    if matches!(support,Ok(true)){return Ok(SourceEpisodeQuery{episode_id:episode_id.into(),kind:preferred.into(),mapped:None});}
    if preferred=="anime"&&matches!(episode_support(base,"series",episode_id).await,Ok(true)){return Ok(SourceEpisodeQuery{episode_id:episode_id.into(),kind:"series".into(),mapped:None});}
    Err(support.err().unwrap_or("Tipo de conteúdo não aceito por esta fonte".into()))
}
// The alternative ID is allowed only when both verified coordinate systems
// identify the same first part. A local S01 in a sequel never authorizes it.
fn equivalent_first_part(mapped: &crate::episode_ids::ImdbEpisode, identity: Option<&crate::stream_identity::SeasonIdentity>) -> bool {
    mapped.season==1 && mapped.canonical_season==1 && !mapped.changes_coordinates()
        && identity.map(|id|!id.has_prequel).unwrap_or(false)
}

pub async fn resolve_addon_episode(
    base:&str,preferred:&str,episode_id:&str,
    mapped:&Result<Option<crate::episode_ids::ImdbEpisode>,String>,
    identity:Option<&crate::stream_identity::SeasonIdentity>,season:i64,episode:f64,
)->Result<(Vec<StreamSource>,usize),String>{
    let query=source_episode_query(base,preferred,episode_id,mapped,identity).await?;
    let mut options=streams(&query.episode_id,"",&format!("addon:{base}|{}",query.kind)).await?;
    let mut rejected=if let Some(converted)=query.mapped.as_ref(){
        if uses_nyaa_batches(base){crate::stream_identity::filter_nyaa_streams(&mut options,converted,identity)}
        else if uses_explicit_season_ids(base){crate::stream_identity::filter_mapped_streams(&mut options,converted)}
        else{crate::stream_identity::filter_episode_streams(&mut options,identity,converted.season,converted.episode as f64)}
    }else{crate::stream_identity::filter_episode_streams(&mut options,identity,season as u64,episode)};
    if options.is_empty() && uses_explicit_season_ids(base) && !uses_nyaa_batches(base)
        && query.mapped.as_ref().map(|m|equivalent_first_part(m,identity)).unwrap_or(false)
        && matches!(episode_support(base,preferred,episode_id).await,Ok(true)) {
        // Both IDs were mapped per video. This is the same episode's declared
        // canonical ID, not a title search or a season-one fallback for sequels.
        let mut canonical=streams(episode_id,"",&format!("addon:{base}|{preferred}")).await?;
        rejected+=crate::stream_identity::filter_episode_streams(&mut canonical,identity,season as u64,episode);
        rejected+=crate::stream_identity::filter_mapped_streams(&mut canonical,query.mapped.as_ref().unwrap());
        options=canonical;
    }
    if let Some(converted)=query.mapped.as_ref(){
        for stream in options.iter_mut().filter(|s|s.format=="Torrent"){
            stream.episode_target=Some(crate::models::TorrentEpisodeTarget{season:converted.season,episode:converted.episode});
        }
    }
    Ok((options,rejected))
}

pub async fn stream_season_identity(anime_id:&str)->Result<Option<crate::stream_identity::SeasonIdentity>,String>{
    let Some(id)=anime_id.strip_prefix("anilist:") else {return Ok(None);};
    let id=id.parse::<i64>().map_err(|_|"ID AniList inválido")?;
    static IDENTITIES:OnceLock<Mutex<HashMap<i64,(std::time::Instant,crate::stream_identity::SeasonIdentity)>>>=OnceLock::new();
    let cache=IDENTITIES.get_or_init(||Mutex::new(HashMap::new()));
    if let Some(identity)=cache.lock().ok().and_then(|items|items.get(&id).filter(|(time,_)|time.elapsed().as_secs()<3600).map(|(_,value)|value.clone())){return Ok(Some(identity));}
    let result=query_anilist("query StreamSeasonIdentity($id:Int!){Media(id:$id,type:ANIME){id format title{english romaji native} relations{edges{relationType node{id type title{english romaji native}}}}}}",serde_json::json!({"id":id})).await;
    let identity=match result {
        Ok(data) => {
            if data.pointer("/Media/id").and_then(Value::as_i64)!=Some(id) || data.pointer("/Media/relations/edges").and_then(Value::as_array).is_none() {
                return Err("O catálogo não retornou a identidade completa desta obra".into());
            }
            crate::stream_identity::SeasonIdentity::from_media(&data["Media"])?
        },
        Err(error) if crate::anilist_client::is_unavailable(&error) => {
            let canonical=crate::kitsu_identity::canonical_id(anime_id).await.map_err(|_| format!("{error} Também não foi possível confirmar o vínculo desta obra no Kitsu; tente novamente mais tarde."))?;
            crate::kitsu_identity::season_identity(anime_id,&canonical).await?
        },
        Err(error) => return Err(error),
    };
    if let Ok(mut items)=cache.lock(){items.insert(id,(std::time::Instant::now(),identity.clone()));}
    Ok(Some(identity))
}
pub async fn validate_season_mapping(anime_id:&str,canonical_id:&str)->Result<(),String>{
    static VERIFIED:OnceLock<Mutex<HashMap<String,std::time::Instant>>>=OnceLock::new();
    let cache=VERIFIED.get_or_init(||Mutex::new(HashMap::new()));
    let key=format!("{anime_id}|{canonical_id}");
    if cache.lock().ok().and_then(|items|items.get(&key).copied()).map(|time|time.elapsed().as_secs()<3600).unwrap_or(false){return Ok(());}
    let result=validate_season_mapping_uncached(anime_id,canonical_id).await;
    if result.is_ok(){if let Ok(mut items)=cache.lock(){items.insert(key,std::time::Instant::now());}}
    result
}
async fn validate_season_mapping_uncached(anime_id:&str,canonical_id:&str)->Result<(),String>{
    let Some(expected)=anime_id.strip_prefix("anilist:") else {return Ok(());};
    let kitsu=canonical_id.strip_prefix("kitsu:").filter(|id|!id.is_empty()&&id.chars().all(|c|c.is_ascii_digit())).ok_or("A fonte não forneceu um ID Kitsu verificável para esta temporada")?;
    static MAPPINGS:OnceLock<Mutex<HashMap<String,(std::time::Instant,Value)>>>=OnceLock::new();
    let cache=MAPPINGS.get_or_init(||Mutex::new(HashMap::new()));
    let existing=cache.lock().ok().and_then(|items|items.get(kitsu).filter(|(time,_)|time.elapsed().as_secs()<3600).map(|(_,value)|value.clone()));
    let mapping=if let Some(value)=existing {value} else {
        let value=client()?.get(format!("https://kitsu.io/api/edge/anime/{kitsu}/mappings?page[limit]=20")).send().await.map_err(|_|"Não foi possível acessar o Kitsu para conferir a temporada. Verifique a conexão ou bloqueios da rede e tente novamente.")?.error_for_status().map_err(|_|"Mapeamento de temporada indisponível")?.json::<Value>().await.map_err(|_|"Mapeamento de temporada inválido")?;
        if let Ok(mut items)=cache.lock(){items.insert(kitsu.into(),(std::time::Instant::now(),value.clone()));}value
    };
    if let Some(actual)=mapped_id(&mapping,"anilist/anime") {
        return if actual==expected {Ok(())} else {Err("A fonte retornou outra temporada; reprodução bloqueada para evitar episódios incorretos".into())};
    }
    // A reverse mapping also explicitly names both catalog owners. It does
    // not require AniList's idMal API when the forward response omits AniList.
    if let Ok(expected_canonical)=crate::kitsu_identity::canonical_id(anime_id).await {
        return if expected_canonical==canonical_id {Ok(())} else {Err("A fonte retornou outra temporada; reprodução bloqueada para evitar episódios incorretos".into())};
    }
    if let Some(mal)=mapped_id(&mapping,"myanimelist/anime") {
        let id=expected.parse::<i64>().map_err(|_|"ID AniList inválido")?;
        let data=query_anilist("query SeasonIdentity($id:Int!){Media(id:$id,type:ANIME){idMal}}",serde_json::json!({"id":id})).await?;
        if data.pointer("/Media/idMal").and_then(Value::as_i64).map(|id|id.to_string())==Some(mal){return Ok(());}
    }
    Err("Não foi possível confirmar que a fonte pertence a esta temporada".into())
}
pub async fn validate_episode_identity(anime_id:&str,episode_id:&str)->Result<(),String>{
    if !anime_id.starts_with("anilist:"){return Ok(());}
    let parts=episode_id.split(':').collect::<Vec<_>>();
    if parts.len()<3||parts[0]!="kitsu" {return Err("O episódio não tem identificação de temporada verificável".into());}
    validate_season_mapping(anime_id,&format!("kitsu:{}",parts[1])).await
}
pub async fn streams(
    episode_id: &str,
    language: &str,
    provider: &str,
) -> Result<Vec<StreamSource>, String> {
    if let Some(spec)=provider.strip_prefix("addon:") {
        let (base,kind)=spec.rsplit_once('|').unwrap_or((spec,"series"));
        let url=format!("{}/stream/{}/{}.json",base.trim_end_matches('/'),kind,urlencoding::encode(episode_id));
        let response=client()?.get(url).timeout(addon_timeout(base)).send().await.map_err(|_|"Falha de rede ou timeout ao consultar os vídeos")?;
        if !response.status().is_success(){return Err(format!("Falha ao consultar vídeos: HTTP {}",response.status().as_u16()));}
        let json:Value=response.json().await.map_err(|_|"Resposta de vídeos inválida: não retornou JSON")?;
        let items=json.get("streams").and_then(Value::as_array).ok_or("Resposta inválida: falta a lista streams")?;
        if items.is_empty(){return Ok(Vec::new());}
        if json.get("streams").and_then(Value::as_array).map(|items|!items.is_empty()&&items.iter().all(|item|stream_notice(item))).unwrap_or(false){return Err("A fonte retornou um aviso de bloqueio, não um episódio".into());}
        let mut out=json.get("streams").and_then(Value::as_array).into_iter().flatten().filter_map(|s| {
            if stream_notice(s){return None;}
            let torrent_hash=s.get("infoHash").and_then(Value::as_str).filter(|hash|hash.len()==40&&hash.chars().all(|c|c.is_ascii_hexdigit()));
            let raw=s.get("url").and_then(Value::as_str).unwrap_or("");
            let is_torrent=torrent_hash.is_some()||raw.starts_with("magnet:")||raw.split('?').next().unwrap_or("").to_lowercase().ends_with(".torrent")||s.get("torrentFile").and_then(Value::as_str).is_some();
            let torrent_url=if let Some(hash)=torrent_hash {
                let mut url=format!("magnet:?xt=urn:btih:{}",hash.to_lowercase());
                for tracker in s.get("sources").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter_map(|value|value.strip_prefix("tracker:")){url.push_str(&format!("&tr={}",urlencoding::encode(tracker)));}url
            } else {s.get("torrentFile").and_then(Value::as_str).unwrap_or(raw).to_string()};
            let url=torrent_url.as_str();
            let parsed=reqwest::Url::parse(url).ok()?;
            if !matches!(parsed.scheme(),"http"|"https"|"magnet") {return None}
            let title=s.get("title").or_else(||s.get("description")).and_then(Value::as_str).unwrap_or("");
            let name=s.get("name").and_then(Value::as_str).unwrap_or("");
            let filename=s.pointer("/behaviorHints/filename").and_then(Value::as_str).unwrap_or("");
            let description=if filename.is_empty(){format!("{name} {title}")}else{format!("{name} {title}\nArquivo: {filename}")};
            let lower=description.to_lowercase();
            let audio=if Regex::new(r"(?i)\b(dublado|dubbed|dub)\b").ok()?.is_match(&lower) {"Dublado"} else if Regex::new(r"(?i)\b(legendado|subbed|sub)\b").ok()?.is_match(&lower) {"Legendado"} else {"Idioma não informado"};
            let hls=!is_torrent&&parsed.path().to_lowercase().ends_with(".m3u8");
            let format=if is_torrent {"Torrent"} else if hls {"HLS"} else if parsed.path().to_lowercase().ends_with(".mp4") {"MP4"} else {"Vídeo direto"};
            let host=reqwest::Url::parse(base).ok().and_then(|u|u.host_str().map(str::to_owned)).unwrap_or_default();
            Some(StreamSource{url:url.into(),quality:description.clone(),language:audio.into(),format:format.into(),is_hls:hls,title:title.lines().find(|line|!line.trim().is_empty()).unwrap_or("").trim().into(),seeders:stream_seeders(s,&description),episode_target:None,requires_file_selection:false,torrent_file_index:s.get("fileIdx").and_then(Value::as_u64).map(|index|index as usize),source:if name.is_empty(){host}else{format!("{name} · {host}")}})
        }).collect::<Vec<_>>();
        if uses_explicit_season_ids(base) {
            for batch in out.chunks_mut(3) {
                // Dropping an addon lookup must also abort its nested probes.
                let mut probes=tokio::task::JoinSet::new();
                for (index,stream) in batch.iter().enumerate() {
                    let url=stream.url.clone();
                    let probe=stream.format!="Torrent"&&!stream.is_hls;
                    probes.spawn(async move {(index,probe&&hls_response(&url).await)});
                }
                while let Some(result)=probes.join_next().await {
                    if let Ok((index,true))=result {batch[index].is_hls=true;batch[index].format="HLS".into();}
                }
            }
        }
        return if out.is_empty(){Err("Fonte respondeu, mas não ofereceu URL de vídeo ou torrent compatível".into())}else{Ok(out)}
    }
    let url = if provider == "goyabu" {
        if episode_id.starts_with('?') {
            format!("https://goyabu.to/{episode_id}")
        } else {
            format!("https://goyabu.to/?p={episode_id}")
        }
    } else {
        format!(
            "https://animefire.io/{}",
            episode_id.trim_start_matches('/')
        )
    };
    let body = fetch(&url).await?;
    let re = Regex::new(r#"https?://[^\"'\s\\]+(?:\.m3u8|\.mp4)[^\"'\s\\]*"#).unwrap();
    let mut out = Vec::new();
    for m in re.find_iter(&body) {
        let u = m.as_str().replace("\\/", "/");
        if out.iter().any(|s: &StreamSource| s.url == u) {
            continue;
        }
        let hls = u.contains(".m3u8");
        out.push(StreamSource {
            url: u,
            quality: "best".into(),
            language: language.into(),
            format: if hls { "m3u8".into() } else { "mp4".into() },
            is_hls: hls,
            source: provider.into(),
            torrent_file_index: None,
            requires_file_selection: false,
            title:String::new(),seeders:None,episode_target:None,
        });
    }
    if out.is_empty() {
        Err("Nenhuma fonte de vídeo direta encontrada".into())
    } else {
        Ok(out)
    }
}

fn stream_seeders(item:&Value,label:&str)->Option<u64> {
    for key in ["seeders","seeds"] {if let Some(n)=item.get(key).and_then(Value::as_u64){return Some(n);}}
    static SEEDS:OnceLock<Regex>=OnceLock::new();
    let re=SEEDS.get_or_init(||Regex::new(r"(?i)(?:👥|\bseeders?\s*[:=]?)\s*(\d+(?:[.,]\d{3})*)(?:\b|\s)").unwrap());
    re.captures(label).and_then(|c|c[1].replace([',','.'],"").parse().ok())
}

fn stream_notice(item:&Value)->bool {
    let label=format!("{} {} {}",item.get("name").and_then(Value::as_str).unwrap_or(""),item.get("title").and_then(Value::as_str).unwrap_or(""),item.get("description").and_then(Value::as_str).unwrap_or("")).to_lowercase();
    ["muitas requisições","muitas requisicoes","too many requests","rate limit","(banned)","aguarde 5 minutos","video de aviso","vídeo de aviso"].iter().any(|hint|label.contains(hint))
}
