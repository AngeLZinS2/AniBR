use std::{sync::{Arc,Mutex},collections::HashSet,io::SeekFrom};
use axum::{Router,routing::get,extract::{State,Path},http::{HeaderMap,StatusCode},response::{Response,IntoResponse},body::Body};
use librqbit::{Session,SessionOptions,Api,AddTorrent,AddTorrentOptions};
use serde::Serialize;
use tokio::{sync::OnceCell,io::{AsyncReadExt,AsyncSeekExt}};

static ENGINE:OnceCell<Arc<Engine>>=OnceCell::const_new();
struct Engine {api:Api,token:String,port:u16,active:Mutex<Option<ActiveTorrent>>,folder:std::path::PathBuf,operations:tokio::sync::Mutex<()>,preparing:std::sync::atomic::AtomicUsize}
struct ActiveTorrent {id:usize,file:usize,request_id:Option<String>}
#[derive(Serialize)]
pub struct TorrentFile {index:usize,name:String,bytes:u64}
#[derive(Serialize)]
pub struct PreparedTorrent {id:usize,files:Vec<TorrentFile>}
#[derive(Serialize)]
pub struct TorrentPlayback {url:String,file:String}
fn video_file(name:&str)->bool {
    let lower=name.to_lowercase();
    [".mp4",".m4v",".webm",".mkv",".avi",".mov",".ts"].iter().any(|ext|lower.ends_with(ext))
        && !lower.contains("sample")
}
fn valid_torrent_input(input:&str)->bool {
    if let Ok(url)=reqwest::Url::parse(input){
        return matches!(url.scheme(),"http"|"https")||(url.scheme()=="magnet"&&url.query_pairs().any(|(key,value)|key=="xt"&&value.starts_with("urn:btih:")));
    }false
}
async fn engine()->Result<Arc<Engine>,String>{
    ENGINE.get_or_try_init(||async {
        #[cfg(not(test))]
        let folder=crate::config::torrent_cache_dir();
        #[cfg(test)]
        let folder=std::env::temp_dir().join(format!("anipt-torrent-test-{}",uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).map_err(|_|"Não foi possível criar cache de torrents")?;
        let options=SessionOptions{listen:None,persistence:None,disable_local_service_discovery:true,..Default::default()};
        #[cfg(test)]
        let options=SessionOptions{dht:None,..options};
        let session=Session::new_with_opts(folder.clone(),options).await.map_err(|error|format!("Motor torrent: {error}"))?;
        let listener=tokio::net::TcpListener::bind("127.0.0.1:0").await.map_err(|_|"Não foi possível abrir streaming local")?;
        let port=listener.local_addr().map_err(|_|"Porta local indisponível")?.port();
        let engine=Arc::new(Engine{api:Api::new(session,None),token:uuid::Uuid::new_v4().simple().to_string(),port,active:Mutex::new(None),folder,operations:tokio::sync::Mutex::new(()),preparing:std::sync::atomic::AtomicUsize::new(0)});
        let app=Router::new().route("/{token}/{id}/{file}",get(stream_file).options(stream_preflight)).with_state(engine.clone());
        tauri::async_runtime::spawn(async move{let _=axum::serve(listener,app).await;});
        Ok::<_,String>(engine)
    }).await.cloned()
}
/// Preparations may wait for peers without holding the playback mutation lock.
/// Their lease prevents cache cleanup from deleting files/metadata mid-prepare.
struct Preparation<'a>(&'a std::sync::atomic::AtomicUsize);
impl Drop for Preparation<'_> {
    fn drop(&mut self) { self.0.fetch_sub(1, std::sync::atomic::Ordering::SeqCst); }
}
async fn preparation<'a>(engine: &'a Engine, request: &crate::playback_requests::PlaybackRequest) -> Result<Preparation<'a>, String> {
    let _operation = request.run(engine.operations.lock()).await?;
    request.check()?;
    engine.preparing.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    Ok(Preparation(&engine.preparing))
}
#[tauri::command]
pub async fn prepare_torrent(input: String, request_id: Option<String>) -> Result<PreparedTorrent, String> {
    let request = crate::playback_requests::request(request_id.as_deref())?;
    request.check()?;
    if !valid_torrent_input(&input) { return Err("Magnet ou URL torrent inválido".into()); }
    let engine = request.run(engine()).await??;
    let _preparation = preparation(&engine, &request).await?;
    let response = request.run(tokio::time::timeout(std::time::Duration::from_secs(90),
        engine.api.api_add_torrent(AddTorrent::from_url(&input), Some(AddTorrentOptions {
            paused: true, only_files: Some(vec![]),
            sub_folder: Some(uuid::Uuid::new_v4().simple().to_string()), ..Default::default()
        }))
    )).await?.map_err(|_| "Torrent sem metadados após 90 segundos; pode não ter peers")?
        .map_err(|_| "Não foi possível obter metadados do torrent")?;
    let id = response.id.ok_or("Torrent sem identificação local")?;
    let handle = engine.api.mgr_handle(id.into()).map_err(|_| "Torrent indisponível")?;
    request.run(tokio::time::timeout(std::time::Duration::from_secs(45), handle.wait_until_initialized()))
        .await?.map_err(|_| "Metadados do torrent demoraram demais")?.map_err(|_| "Falha ao inicializar torrent")?;
    let details = engine.api.api_torrent_details(id.into()).map_err(|_| "Arquivos do torrent indisponíveis")?;
    let files = details.files.unwrap_or_default().into_iter().enumerate()
        .filter(|(_, file)| video_file(&file.name))
        .map(|(index, file)| TorrentFile { index, name: file.name, bytes: file.length }).collect::<Vec<_>>();
    if files.is_empty() { return Err("O torrent não contém arquivos de vídeo reconhecidos".into()); }
    // Added handles remain paused with no selected files until start_torrent;
    // cancellation must not forget a handle that another session may reuse.
    request.check()?;
    Ok(PreparedTorrent { id, files })
}
#[tauri::command]
pub async fn start_torrent(id:usize,file:usize,request_id:Option<String>)->Result<TorrentPlayback,String>{
    let request=crate::playback_requests::request(request_id.as_deref())?;
    request.check()?;
    let engine=request.run(engine()).await??;
    let _operation=request.run(engine.operations.lock()).await?;
    request.check()?;
    let details=engine.api.api_torrent_details(id.into()).map_err(|_|"Torrent indisponível")?;
    let files=details.files.ok_or("Torrent sem lista de arquivos")?;
    let selected=files.get(file).filter(|file|video_file(&file.name)).ok_or("Escolha um arquivo de vídeo válido")?;
    if selected.length>32*1024*1024*1024{return Err("Arquivo maior que o limite de cache de 32 GB por vídeo".into());}
    #[cfg(not(test))]
    {
        let quota=crate::config::load()?.cache_quota_gb.clamp(1,256)*1024*1024*1024;
        let path=selected.components.iter().fold(std::path::PathBuf::from(&details.output_folder),|path,part|path.join(part));
        let existing=std::fs::metadata(path).map(|m|m.len()).unwrap_or(0);
        if cache_would_exceed(folder_bytes(&engine.folder)?,existing,selected.length,quota){return Err("Quota global do cache atingida. Limpe os torrents inativos ou aumente a quota nas configurações.".into());}
    }
    let previous=engine.active.lock().map_err(|_|"Estado torrent indisponível")?.take();
    if let Some(previous)=previous{let _=engine.api.api_torrent_action_pause(previous.id.into()).await;}
    engine.api.api_torrent_action_update_only_files(id.into(),&HashSet::from([file])).await.map_err(|_|"Não foi possível selecionar o arquivo")?;
    engine.api.api_torrent_action_start(id.into()).await.map_err(|_|"Não foi possível iniciar torrent")?;
    if let Err(error)=request.check(){let _=engine.api.api_torrent_action_pause(id.into()).await;return Err(error);}
    *engine.active.lock().map_err(|_|"Estado torrent indisponível")?=Some(ActiveTorrent{id,file,request_id});
    Ok(TorrentPlayback{url:format!("http://127.0.0.1:{}/{}/{id}/{file}",engine.port,engine.token),file:selected.name.clone()})
}
#[tauri::command]
pub async fn stop_torrent(id: usize, request_id: Option<String>) -> Result<(), String> {
    if let Some(engine) = ENGINE.get() {
        // Start and stop must share the same mutation lock. An old UI response
        // may refer to the same infohash/id now playing in a newer request.
        let _operation = engine.operations.lock().await;
        let matches = {
            let active = engine.active.lock().map_err(|_| "Estado torrent indisponível")?;
            active.as_ref().is_some_and(|active| active.id == id &&
                request_id.as_ref().map(|owner| active.request_id.as_ref() == Some(owner)).unwrap_or(true))
        };
        if request_id.is_some() && !matches { return Ok(()); }
        if matches { *engine.active.lock().map_err(|_| "Estado torrent indisponível")? = None; }
        engine.api.api_torrent_action_pause(id.into()).await.map_err(|_| "Não foi possível pausar torrent")?;
    }
    Ok(())
}
#[tauri::command]
pub async fn torrent_stats(id:usize)->Result<serde_json::Value,String>{
    let engine=ENGINE.get().ok_or("Torrent não iniciado")?;
    serde_json::to_value(engine.api.api_stats_v1(id.into()).map_err(|_|"Estatísticas indisponíveis")?).map_err(|_|"Estatísticas inválidas".into())
}
fn folder_bytes(folder:&std::path::Path)->Result<u64,String>{
    if !folder.exists(){return Ok(0)}
    let mut bytes=0u64;
    for entry in std::fs::read_dir(folder).map_err(|_|"Cache indisponível")?{
        let entry=entry.map_err(|_|"Entrada de cache indisponível")?;let meta=entry.path().symlink_metadata().map_err(|_|"Metadados de cache indisponíveis")?;
        if meta.file_type().is_symlink(){continue}
        if meta.is_dir(){bytes=bytes.saturating_add(folder_bytes(&entry.path())?)}else{bytes=bytes.saturating_add(meta.len())}
    }Ok(bytes)
}
fn cache_would_exceed(current:u64,existing:u64,selected:u64,quota:u64)->bool{current.saturating_sub(existing).saturating_add(selected)>quota}
fn clear_owned_folders(root:&std::path::Path)->Result<u64,String>{
    if root.symlink_metadata().map_err(|_|"Cache indisponível")?.file_type().is_symlink(){return Err("O cache não pode ser um link para outra pasta.".into());}
    let root=root.canonicalize().map_err(|_|"Cache indisponível")?;let before=folder_bytes(&root)?;
    for entry in std::fs::read_dir(&root).map_err(|_|"Cache indisponível")?{
        let entry=entry.map_err(|_|"Entrada indisponível")?;let name=entry.file_name().to_string_lossy().into_owned();let meta=entry.path().symlink_metadata().map_err(|_|"Cache indisponível")?;
        if meta.file_type().is_symlink()||!meta.is_dir()||name.len()!=32||!name.chars().all(|c|c.is_ascii_hexdigit()){continue}
        let path=entry.path().canonicalize().map_err(|_|"Pasta indisponível")?;
        if path.starts_with(&root)&&path!=root{std::fs::remove_dir_all(&path).map_err(|_|"Não foi possível limpar arquivos inativos")?;}
    }Ok(before.saturating_sub(folder_bytes(&root)?))
}
#[tauri::command]
pub fn torrent_cache_info()->Result<serde_json::Value,String>{
    let folder=ENGINE.get().map(|e|e.folder.clone()).unwrap_or_else(crate::config::torrent_cache_dir);
    let active=ENGINE.get().map(|e|e.active.lock().map(|a|a.is_some()).unwrap_or(true)).unwrap_or(false);
    Ok(serde_json::json!({"path":folder.to_string_lossy(),"bytes":folder_bytes(&folder)?,"active":active}))
}
#[tauri::command]
pub async fn clear_torrent_cache()->Result<serde_json::Value,String>{
    let engine=engine().await?;let _operation=engine.operations.lock().await;
    if engine.preparing.load(std::sync::atomic::Ordering::SeqCst)>0{return Err("Aguarde ou cancele a preparação do torrent antes de limpar o cache.".into());}
    if engine.active.lock().map_err(|_|"Estado do cache indisponível")?.is_some(){return Err("Feche o player antes de limpar o cache.".into());}
    if engine.folder.symlink_metadata().map_err(|_|"Cache indisponível")?.file_type().is_symlink(){return Err("O cache não pode ser um link para outra pasta.".into());}
    let root=engine.folder.canonicalize().map_err(|_|"Cache indisponível")?;
    for torrent in engine.api.api_torrent_list().torrents{
        let path=std::path::PathBuf::from(torrent.output_folder).canonicalize().map_err(|_|"Pasta do torrent indisponível")?;
        if !path.starts_with(&root)||path==root{return Err("A pasta não pertence ao cache gerenciado.".into());}
        if let Some(id)=torrent.id{engine.api.api_torrent_action_forget(id.into()).await.map_err(|_|"Não foi possível liberar um torrent inativo")?;}
    }
    Ok(serde_json::json!({"bytes":clear_owned_folders(&engine.folder)?}))
}
fn byte_range(header:Option<&str>,length:u64)->Result<(u64,u64,bool),()>{
    if length==0{return Err(());}
    let Some(header)=header else{return Ok((0,length-1,false));};
    let (start,end)=header.strip_prefix("bytes=").ok_or(())?.split_once('-').ok_or(())?;
    if end.contains(','){return Err(());}
    if start.is_empty(){let suffix=end.parse::<u64>().map_err(|_|())?;if suffix==0{return Err(());}return Ok((length.saturating_sub(suffix),length-1,true));}
    let start=start.parse::<u64>().map_err(|_|())?;let end=if end.is_empty(){length-1}else{end.parse::<u64>().map_err(|_|())?.min(length-1)};
    if start>=length||end<start{return Err(());}Ok((start,end,true))
}
fn subtitle_origin(origin:&str)->bool{
    if origin=="tauri://localhost"{return true;}
    reqwest::Url::parse(origin).ok().is_some_and(|url|matches!(url.scheme(),"http"|"https")&&matches!(url.host_str(),Some("tauri.localhost"|"localhost"|"127.0.0.1"))&&url.username().is_empty()&&url.password().is_none()&&url.path()=="/"&&url.query().is_none()&&url.fragment().is_none())
}
fn stream_cors(response:&mut Response,headers:&HeaderMap){
    if let Some(origin)=headers.get("origin").filter(|v|v.to_str().ok().is_some_and(subtitle_origin)){
        response.headers_mut().insert("access-control-allow-origin",origin.clone());
        response.headers_mut().insert("vary","Origin".parse().unwrap());
        response.headers_mut().insert("access-control-expose-headers","Content-Range, Content-Length, Accept-Ranges".parse().unwrap());
    }
}
async fn stream_preflight(State(engine):State<Arc<Engine>>,Path((token,id,file)):Path<(String,usize,usize)>,headers:HeaderMap)->Response{
    if token!=engine.token||engine.active.lock().ok().and_then(|active|active.as_ref().map(|active|(active.id,active.file)))!=Some((id,file)){return StatusCode::NOT_FOUND.into_response();}
    if !headers.get("origin").and_then(|v|v.to_str().ok()).is_some_and(subtitle_origin){return StatusCode::FORBIDDEN.into_response();}
    let mut response=StatusCode::NO_CONTENT.into_response();stream_cors(&mut response,&headers);
    response.headers_mut().insert("access-control-allow-methods","GET, HEAD, OPTIONS".parse().unwrap());
    response.headers_mut().insert("access-control-allow-headers","Range".parse().unwrap());
    response.headers_mut().insert("access-control-allow-private-network","true".parse().unwrap());response
}
async fn stream_file(State(engine):State<Arc<Engine>>,Path((token,id,file)):Path<(String,usize,usize)>,headers:HeaderMap)->Response{
    if token!=engine.token||engine.active.lock().ok().and_then(|active|active.as_ref().map(|active|(active.id,active.file)))!=Some((id,file)){return StatusCode::NOT_FOUND.into_response();}
    if headers.get("origin").is_some_and(|v|!v.to_str().ok().is_some_and(subtitle_origin)){return StatusCode::FORBIDDEN.into_response();}
    let Ok(mut stream)=engine.api.api_stream(id.into(),file).await else{return StatusCode::NOT_FOUND.into_response();};
    let length=stream.len();let Ok((start,end,partial))=byte_range(headers.get("range").and_then(|v|v.to_str().ok()),length)else{return (StatusCode::RANGE_NOT_SATISFIABLE,[("Content-Range",format!("bytes */{length}"))]).into_response();};
    if stream.seek(SeekFrom::Start(start)).await.is_err(){return StatusCode::INTERNAL_SERVER_ERROR.into_response();}
    let body=Body::from_stream(tokio_util::io::ReaderStream::with_capacity(stream.take(end-start+1),65536));
    let mut response=Response::new(body);*response.status_mut()=if partial{StatusCode::PARTIAL_CONTENT}else{StatusCode::OK};
    let mime=engine.api.torrent_file_mime_type(id.into(),file).unwrap_or("application/octet-stream");
    for (key,value) in [("content-type",mime.to_string()),("accept-ranges","bytes".into()),("content-length",(end-start+1).to_string()),("cache-control","no-store".into())]{if let Ok(value)=value.parse(){response.headers_mut().insert(key,value);}}
    if partial{response.headers_mut().insert("content-range",format!("bytes {start}-{end}/{length}").parse().unwrap());}stream_cors(&mut response,&headers);response
}
#[cfg(test)]
mod tests{
    use super::*;
    static TRANSFER_TEST_LOCK:std::sync::Mutex<()>=std::sync::Mutex::new(());
    #[test]
    fn slow_metadata_is_cancellable_without_locking_playback_or_cache_cleanup() {
        let _serial = TRANSFER_TEST_LOCK.lock().unwrap();
        tauri::async_runtime::block_on(async {
            let (started, mut received) = tokio::sync::mpsc::unbounded_channel();
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let app = Router::new().route("/slow.torrent", get(move || {
                let started = started.clone();
                async move {
                    started.send(()).unwrap();
                    std::future::pending::<String>().await
                }
            }));
            let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
            let request_id = uuid::Uuid::new_v4().to_string();
            let pending_id = request_id.clone();
            let pending = tokio::spawn(async move {
                prepare_torrent(format!("http://{address}/slow.torrent"), Some(pending_id)).await
            });
            tokio::time::timeout(std::time::Duration::from_secs(3), received.recv()).await.unwrap().unwrap();
            let engine = engine().await.unwrap();
            assert!(engine.operations.try_lock().is_ok(), "network wait must not hold mutation lock");
            assert_eq!(engine.preparing.load(std::sync::atomic::Ordering::SeqCst), 1);
            assert!(clear_torrent_cache().await.unwrap_err().contains("preparação"),
                "cache cleanup must refuse while a preparation lease is active");
            crate::playback_requests::cancel_playback_request(request_id).unwrap();
            let result = tokio::time::timeout(std::time::Duration::from_secs(2), pending).await.unwrap().unwrap();
            assert!(matches!(result, Err(ref error) if error == crate::playback_requests::CANCELLED));
            assert_eq!(engine.preparing.load(std::sync::atomic::Ordering::SeqCst), 0);
            assert!(engine.operations.try_lock().is_ok());
            server.abort();
        });
    }
    #[test]
    fn stale_owner_cannot_stop_a_new_request_reusing_the_same_infohash() {
        let _serial = TRANSFER_TEST_LOCK.lock().unwrap();
        tauri::async_runtime::block_on(async {
            let engine = engine().await.unwrap();
            let folder = std::env::temp_dir().join(format!("anibr-owner-test-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.join("owner-fixture.mp4");
            let data = uuid::Uuid::new_v4().as_bytes().repeat(256);
            std::fs::write(&path, &data).unwrap();
            let meta = librqbit::create_torrent(&path, Default::default(), &librqbit::spawn_utils::BlockingSpawner::new(1)).await.unwrap();
            let options = || Some(AddTorrentOptions {
                paused: true, overwrite: true, output_folder: Some(folder.to_string_lossy().into_owned()),
                disable_trackers: true, ..Default::default()
            });
            let first = engine.api.api_add_torrent(AddTorrent::from_bytes(meta.as_bytes().unwrap()), options()).await.unwrap();
            let id = first.id.unwrap();
            engine.api.mgr_handle(id.into()).unwrap().wait_until_initialized().await.unwrap();
            let old_owner = uuid::Uuid::new_v4().to_string();
            start_torrent(id, 0, Some(old_owner.clone())).await.unwrap();
            let second = engine.api.api_add_torrent(AddTorrent::from_bytes(meta.as_bytes().unwrap()), options()).await.unwrap();
            assert_eq!(second.id, Some(id), "librqbit must reuse an already-managed infohash");
            let new_owner = uuid::Uuid::new_v4().to_string();
            let playback = start_torrent(id, 0, Some(new_owner.clone())).await.unwrap();
            crate::playback_requests::cancel_playback_request(old_owner.clone()).unwrap();
            stop_torrent(id, Some(old_owner)).await.unwrap();
            assert_eq!(engine.active.lock().unwrap().as_ref().unwrap().request_id.as_deref(), Some(new_owner.as_str()));
            let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(3)).build().unwrap();
            let response = client.get(&playback.url).header("Range", "bytes=0-15").send().await.unwrap();
            assert_eq!(response.status().as_u16(), 206);
            assert_eq!(response.bytes().await.unwrap().as_ref(), &data[..16]);
            stop_torrent(id, Some(new_owner)).await.unwrap();
            assert_eq!(client.get(playback.url).send().await.unwrap().status().as_u16(), 404);
            engine.api.api_torrent_action_forget(id.into()).await.unwrap();
            std::fs::remove_dir_all(folder).unwrap();
        });
    }
    #[test]fn quota_counts_existing_cache_without_double_counting_the_selected_file(){assert!(!cache_would_exceed(10,6,6,10));assert!(cache_would_exceed(10,6,9,10));assert!(cache_would_exceed(u64::MAX,0,100,16));}
    #[test]fn cache_cleanup_only_removes_managed_folders(){
        let root=std::env::temp_dir().join(format!("anibr-cache-test-{}",uuid::Uuid::new_v4()));let owned=root.join(uuid::Uuid::new_v4().simple().to_string());let unmanaged=root.join("user-notes");std::fs::create_dir_all(&owned).unwrap();std::fs::create_dir_all(&unmanaged).unwrap();std::fs::write(owned.join("episode.mp4"),[1u8;32]).unwrap();std::fs::write(unmanaged.join("keep.txt"),[2u8;5]).unwrap();assert_eq!(folder_bytes(&root).unwrap(),37);assert_eq!(clear_owned_folders(&root).unwrap(),32);assert!(unmanaged.join("keep.txt").exists());assert_eq!(folder_bytes(&root).unwrap(),5);std::fs::remove_dir_all(root).unwrap();
    }
    #[test]fn preparing_metadata_keeps_all_video_files_unselected(){
        let _guard=TRANSFER_TEST_LOCK.lock().unwrap();
        tauri::async_runtime::block_on(async{
            let folder=std::env::temp_dir().join(format!("anibr-metadata-test-{}",uuid::Uuid::new_v4()));std::fs::create_dir_all(&folder).unwrap();let path=folder.join("metadata-only.mp4");std::fs::write(&path,[7u8;64]).unwrap();
            let torrent=librqbit::create_torrent(&path,Default::default(),&librqbit::spawn_utils::BlockingSpawner::new(1)).await.unwrap();let bytes=torrent.as_bytes().unwrap();
            let listener=tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();let address=listener.local_addr().unwrap();let app=Router::new().route("/fixture.torrent",get(move||{let bytes=bytes.clone();async move{bytes}}));let server=tokio::spawn(async move{axum::serve(listener,app).await.unwrap()});
            let prepared=prepare_torrent(format!("http://{address}/fixture.torrent"),None).await.unwrap();let engine=engine().await.unwrap();let details=engine.api.api_torrent_details(prepared.id.into()).unwrap();assert!(details.files.unwrap().iter().all(|file|!file.included));assert_eq!(engine.api.api_stats_v1(prepared.id.into()).unwrap().progress_bytes,0);
            engine.api.api_torrent_action_forget(prepared.id.into()).await.unwrap();server.abort();std::fs::remove_dir_all(folder).unwrap();
        });
    }
    #[test]fn ranges_support_seek_and_suffix(){assert_eq!(byte_range(Some("bytes=10-19"),100),Ok((10,19,true)));assert_eq!(byte_range(Some("bytes=-5"),100),Ok((95,99,true)));assert!(byte_range(Some("bytes=100-"),100).is_err());assert!(byte_range(Some("bytes=0-1,5-9"),100).is_err());}
    #[test]fn subtitles_only_allow_local_app_origins(){for origin in ["http://tauri.localhost","https://tauri.localhost","tauri://localhost","http://127.0.0.1:5173","http://localhost:5173"]{assert!(subtitle_origin(origin));}for origin in ["null","https://evil.example","http://localhost.evil.example","http://tauri.localhost@evil.example","file:///C:/private","http://localhost/path"]{assert!(!subtitle_origin(origin));}}
    #[test]fn only_video_inputs(){assert!(video_file("ep01.mp4"));assert!(!video_file("sample.mp4"));assert!(!video_file("setup.exe"));assert!(!valid_torrent_input("file:///C:/private.file"));}
    #[test]fn local_torrent_stream_is_seekable_private_and_stops(){
        let _guard=TRANSFER_TEST_LOCK.lock().unwrap();
        tauri::async_runtime::block_on(async {
            let engine=engine().await.unwrap();
            let folder=std::env::temp_dir().join(format!("anipt-owned-fixture-{}",uuid::Uuid::new_v4()));std::fs::create_dir_all(&folder).unwrap();
            let data=(0..32768).map(|n|(n%251)as u8).collect::<Vec<_>>();let path=folder.join("fixture.mp4");std::fs::write(&path,&data).unwrap();
            let meta=librqbit::create_torrent(&path,Default::default(),&librqbit::spawn_utils::BlockingSpawner::new(1)).await.unwrap();
            let added=engine.api.api_add_torrent(AddTorrent::from_bytes(meta.as_bytes().unwrap()),Some(AddTorrentOptions{paused:true,overwrite:true,output_folder:Some(folder.to_string_lossy().into_owned()),disable_trackers:true,..Default::default()})).await.unwrap();
            let id=added.id.unwrap();engine.api.mgr_handle(id.into()).unwrap().wait_until_initialized().await.unwrap();
            let playback=start_torrent(id,0,None).await.unwrap();
            let client=reqwest::Client::builder().timeout(std::time::Duration::from_secs(10)).build().unwrap();
            let response=client.get(&playback.url).header("Range","bytes=17-42").send().await.unwrap();assert_eq!(response.status().as_u16(),206);assert_eq!(response.bytes().await.unwrap().as_ref(),&data[17..43]);
            let response=client.get(&playback.url).header("Origin","http://tauri.localhost").header("Range","bytes=0-5").send().await.unwrap();assert_eq!(response.headers()["access-control-allow-origin"],"http://tauri.localhost");assert_eq!(response.bytes().await.unwrap().as_ref(),&data[..6]);
            let response=client.get(&playback.url).header("Origin","tauri://localhost").header("Range","bytes=0-5").send().await.unwrap();assert_eq!(response.headers()["access-control-allow-origin"],"tauri://localhost");assert_eq!(response.bytes().await.unwrap().as_ref(),&data[..6]);
            assert_eq!(client.get(&playback.url).header("Origin","https://evil.example").send().await.unwrap().status().as_u16(),403);
            let response=client.request(reqwest::Method::OPTIONS,&playback.url).header("Origin","http://tauri.localhost").header("Access-Control-Request-Headers","range").send().await.unwrap();assert_eq!(response.status().as_u16(),204);assert_eq!(response.headers()["access-control-allow-headers"],"Range");
            let response=client.get(&playback.url).header("Range","bytes=-10").send().await.unwrap();assert_eq!(response.bytes().await.unwrap().as_ref(),&data[data.len()-10..]);
            let forbidden=playback.url.replace(&engine.token,"wrong-token");assert_eq!(client.get(forbidden).send().await.unwrap().status().as_u16(),404);
            stop_torrent(id,None).await.unwrap();assert_eq!(client.get(playback.url).send().await.unwrap().status().as_u16(),404);
            // Exercise actual BitTorrent piece transfer with an isolated local peer.
            use tokio::io::AsyncWriteExt;
            let peer_listener=tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();let peer_address=peer_listener.local_addr().unwrap();
            let peer_data=data.clone();
            let peer=tokio::spawn(async move {
                let (mut socket,_)=peer_listener.accept().await.unwrap();let mut handshake=[0u8;68];socket.read_exact(&mut handshake).await.unwrap();handshake[20..28].fill(0);handshake[48..].fill(b'T');socket.write_all(&handshake).await.unwrap();
                socket.write_all(&[0,0,0,2,5,0x80,0,0,0,1,1]).await.unwrap();
                loop {
                    let Ok(length)=socket.read_u32().await else {break};if length==0{continue}if length>1024{break}
                    let mut message=vec![0;length as usize];if socket.read_exact(&mut message).await.is_err(){break}
                    if message[0]==6&&message.len()==13{
                        let piece=u32::from_be_bytes(message[1..5].try_into().unwrap());let begin=u32::from_be_bytes(message[5..9].try_into().unwrap())as usize;let count=u32::from_be_bytes(message[9..13].try_into().unwrap())as usize;
                        assert_eq!(piece,0);assert!(begin+count<=peer_data.len());
                        socket.write_u32((count+9)as u32).await.unwrap();socket.write_all(&[7]).await.unwrap();socket.write_u32(piece).await.unwrap();socket.write_u32(begin as u32).await.unwrap();socket.write_all(&peer_data[begin..begin+count]).await.unwrap();
                    }
                }
            });
            let source=folder.join("peer-fixture.mp4");std::fs::write(&source,&data).unwrap();
            let meta=librqbit::create_torrent(&source,Default::default(),&librqbit::spawn_utils::BlockingSpawner::new(1)).await.unwrap();
            let destination=folder.join("peer-download");std::fs::create_dir_all(&destination).unwrap();
            let added=engine.api.api_add_torrent(AddTorrent::from_bytes(meta.as_bytes().unwrap()),Some(AddTorrentOptions{paused:true,only_files:Some(vec![]),output_folder:Some(destination.to_string_lossy().into_owned()),disable_trackers:true,initial_peers:Some(vec![peer_address]),..Default::default()})).await.unwrap();let id=added.id.unwrap();
            engine.api.mgr_handle(id.into()).unwrap().wait_until_initialized().await.unwrap();let playback=start_torrent(id,0,None).await.unwrap();
            let response=client.get(&playback.url).header("Range","bytes=17-42").send().await.unwrap();assert_eq!(response.bytes().await.unwrap().as_ref(),&data[17..43]);
            let stats=engine.api.api_stats_v1(id.into()).unwrap();assert!(stats.progress_bytes>0);assert_eq!(stats.uploaded_bytes,0);stop_torrent(id,None).await.unwrap();peer.abort();
        });
    }
}
