//! Shared, bounded transport for AniList's read-only GraphQL catalog.
//!
//! A service outage must not turn every catalog section and playback request
//! into another request. The cooldown is shared by all queries; it deliberately
//! does not cache data, because callers use different catalog/airing lifetimes.
use reqwest::{Client, StatusCode};
use serde_json::Value;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;

const ENDPOINT: &str = "https://graphql.anilist.co";
const USER_AGENT: &str = "AniBR/0.3 (+https://github.com/AngeLZinS2/AniPT)";
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
const SERVICE_COOLDOWN: Duration = Duration::from_secs(60);
const TRANSIENT_COOLDOWN: Duration = Duration::from_secs(15);
const MAX_RATE_LIMIT_SECONDS: u64 = 300;

struct Cooldown {
    until: Instant,
    message: String,
}

struct AniListClient {
    http: Client,
    endpoint: String,
    permits: Semaphore,
    cooldown: Mutex<Option<Cooldown>>,
}

impl AniListClient {
    fn new(endpoint: &str, timeout: Duration) -> Result<Self, String> {
        let http = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(timeout)
            .build()
            .map_err(|_| "Não foi possível preparar a conexão com o AniList".to_string())?;
        Ok(Self {
            http,
            endpoint: endpoint.into(),
            permits: Semaphore::new(2),
            cooldown: Mutex::new(None),
        })
    }

    fn cooldown_error(&self) -> Option<String> {
        let mut cooldown = self
            .cooldown
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        match cooldown.as_ref() {
            Some(state) if state.until > Instant::now() => Some(state.message.clone()),
            _ => {
                *cooldown = None;
                None
            }
        }
    }

    fn unavailable(&self, message: String, duration: Duration) -> String {
        let mut cooldown = self
            .cooldown
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let until = Instant::now() + duration;
        // A concurrent shorter failure must not shorten a service-wide outage.
        if cooldown.as_ref().map_or(true, |state| state.until < until) {
            *cooldown = Some(Cooldown {
                until,
                message: message.clone(),
            });
        }
        message
    }

    async fn query(&self, query: &str, variables: Value) -> Result<Value, String> {
        if !query.trim_start().starts_with("query") || query.contains("mutation") {
            return Err("Somente consultas de catálogo são permitidas".into());
        }
        if let Some(error) = self.cooldown_error() {
            return Err(error);
        }
        let _permit = self
            .permits
            .acquire()
            .await
            .map_err(|_| "Não foi possível preparar a conexão com o AniList".to_string())?;
        // Calls queued before the first failure must also observe its cooldown.
        if let Some(error) = self.cooldown_error() {
            return Err(error);
        }
        let mut response = self.http.post(&self.endpoint)
            .json(&serde_json::json!({ "query": query, "variables": variables }))
            .send().await.map_err(|_| self.unavailable(
                "AniList temporariamente indisponível. Não foi possível conectar ao serviço de catálogo. Tente novamente em instantes.".into(),
                TRANSIENT_COOLDOWN,
            ))?;
        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS {
            let duration = retry_after(
                response
                    .headers()
                    .get(reqwest::header::RETRY_AFTER)
                    .and_then(|value| value.to_str().ok()),
            );
            return Err(self.unavailable(
                "AniList temporariamente indisponível (HTTP 429). O serviço atingiu o limite de consultas. Tente novamente em instantes.".into(),
                duration,
            ));
        }
        if status.is_server_error() {
            return Err(self.unavailable(format!(
                "AniList temporariamente indisponível (HTTP {}). O serviço de catálogo está com instabilidade. Tente novamente em instantes.",
                status.as_u16(),
            ), TRANSIENT_COOLDOWN));
        }
        // Invalid queries and unknown IDs must not activate the fallback,
        // including when their error body cannot be read successfully.
        if !status.is_success() && status != StatusCode::FORBIDDEN {
            return Err(format!(
                "AniList rejeitou a consulta (HTTP {})",
                status.as_u16()
            ));
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| self.unavailable(
            "AniList temporariamente indisponível. A conexão com o serviço de catálogo foi interrompida. Tente novamente em instantes.".into(),
            TRANSIENT_COOLDOWN,
        ))? {
            if bytes.len().saturating_add(chunk.len()) > MAX_BODY_BYTES {
                return Err("AniList retornou uma resposta de catálogo maior que o limite permitido".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        if status == StatusCode::FORBIDDEN {
            let disabled = temporarily_disabled(&String::from_utf8_lossy(&bytes));
            let message = if disabled {
                "AniList indisponível (HTTP 403). O serviço de catálogo está temporariamente fora do ar. Tente novamente em instantes."
            } else {
                "AniList indisponível (HTTP 403). Não foi possível acessar o serviço de catálogo nesta conexão. Tente novamente em instantes."
            };
            return Err(self.unavailable(
                message.into(),
                if disabled {
                    SERVICE_COOLDOWN
                } else {
                    TRANSIENT_COOLDOWN
                },
            ));
        }
        let json: Value = serde_json::from_slice(&bytes)
            .map_err(|_| "AniList retornou uma resposta de catálogo inválida".to_string())?;
        if let Some(errors) = json.get("errors").filter(|errors| {
            !matches!(errors, Value::Null)
                && errors.as_array().map_or(true, |errors| !errors.is_empty())
        }) {
            let detail = graphql_error_detail(errors);
            return Err(format!("AniList rejeitou a consulta: {detail}"));
        }
        json.get("data")
            .filter(|data| !data.is_null())
            .cloned()
            .ok_or_else(|| "AniList não retornou dados".into())
    }
}

fn temporarily_disabled(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    lower.contains("temporarily disabled")
        || lower.contains("temporarily unavailable")
        || lower.contains("severe stability issues")
}

fn retry_after(value: Option<&str>) -> Duration {
    // Retry-After delta-seconds is sufficient here. An HTTP-date or malformed
    // value uses a bounded default rather than relying on the device clock.
    Duration::from_secs(
        value
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(SERVICE_COOLDOWN.as_secs())
            .clamp(1, MAX_RATE_LIMIT_SECONDS),
    )
}

fn graphql_error_detail(errors: &Value) -> String {
    let detail = errors
        .as_array()
        .and_then(|errors| errors.first())
        .and_then(|error| error.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("a resposta contém erros GraphQL");
    detail.chars().take(240).collect()
}

/// Returns true only for operational unavailability, never invalid identities,
/// GraphQL schemas, unknown IDs or rejected non-read-only operations.
pub fn is_unavailable(error: &str) -> bool {
    error.starts_with("AniList indisponível (")
        || error.starts_with("AniList temporariamente indisponível")
}

pub async fn query(query: &str, variables: Value) -> Result<Value, String> {
    static CLIENT: OnceLock<Result<AniListClient, String>> = OnceLock::new();
    match CLIENT.get_or_init(|| AniListClient::new(ENDPOINT, Duration::from_secs(15))) {
        Ok(client) => client.query(query, variables).await,
        Err(error) => Err(error.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{mpsc, Arc};
    use std::thread;

    struct Response {
        status: &'static str,
        body: &'static str,
        retry_after: Option<&'static str>,
        delay: Duration,
    }
    impl Response {
        fn json(status: &'static str, body: &'static str) -> Self {
            Self {
                status,
                body,
                retry_after: None,
                delay: Duration::ZERO,
            }
        }
    }
    struct Server {
        endpoint: String,
        requests: Arc<AtomicUsize>,
        maximum_active: Arc<AtomicUsize>,
        stop: mpsc::Sender<()>,
        task: Option<thread::JoinHandle<()>>,
    }
    impl Drop for Server {
        fn drop(&mut self) {
            let _ = self.stop.send(());
            if let Some(task) = self.task.take() {
                task.join().unwrap();
            }
        }
    }
    fn server(responses: Vec<Response>) -> Server {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}/graphql", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let requests = Arc::new(AtomicUsize::new(0));
        let active = Arc::new(AtomicUsize::new(0));
        let maximum_active = Arc::new(AtomicUsize::new(0));
        let request_count = requests.clone();
        let maximum = maximum_active.clone();
        let (stop, stopped) = mpsc::channel();
        let task = thread::spawn(move || {
            let mut responses = responses.into_iter();
            let mut handlers = Vec::new();
            while stopped.try_recv().is_err() {
                match listener.accept() {
                    Ok((mut socket, _)) => {
                        socket.set_nonblocking(false).unwrap();
                        socket
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .unwrap();
                        let response = responses.next().expect("unexpected HTTP request");
                        request_count.fetch_add(1, Ordering::SeqCst);
                        let current = active.fetch_add(1, Ordering::SeqCst) + 1;
                        maximum.fetch_max(current, Ordering::SeqCst);
                        let active = active.clone();
                        handlers.push(thread::spawn(move || {
                            let mut bytes = Vec::new();
                            let header_end = loop {
                                let mut chunk = [0; 2048];
                                let count = socket.read(&mut chunk).unwrap();
                                assert!(count > 0 && bytes.len() < 32 * 1024);
                                bytes.extend_from_slice(&chunk[..count]);
                                if let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n") { break end + 4; }
                            };
                            let headers = String::from_utf8_lossy(&bytes[..header_end]);
                            assert!(headers.starts_with("POST /graphql HTTP/1.1"));
                            assert!(headers.to_ascii_lowercase().contains("user-agent: anibr/"));
                            let length = headers.lines().find_map(|line| {
                                let (key, value) = line.split_once(':')?;
                                key.eq_ignore_ascii_case("content-length").then(|| value.trim().parse::<usize>().unwrap())
                            }).unwrap();
                            while bytes.len() < header_end + length {
                                let mut chunk = [0; 2048];
                                let count = socket.read(&mut chunk).unwrap();
                                assert!(count > 0);
                                bytes.extend_from_slice(&chunk[..count]);
                            }
                            let body: Value = serde_json::from_slice(&bytes[header_end..header_end + length]).unwrap();
                            assert!(body.get("query").unwrap().as_str().unwrap().trim_start().starts_with("query"));
                            assert!(body.get("variables").is_some());
                            thread::sleep(response.delay);
                            let retry = response.retry_after.map(|value| format!("Retry-After: {value}\r\n")).unwrap_or_default();
                            let header = format!("HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{retry}Connection: close\r\n\r\n", response.status, response.body.len());
                            let _ = socket.write_all(header.as_bytes());
                            let _ = socket.write_all(response.body.as_bytes());
                            active.fetch_sub(1, Ordering::SeqCst);
                        }));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(2))
                    }
                    Err(error) => panic!("fixture accept failed: {error}"),
                }
            }
            for handler in handlers {
                handler.join().unwrap();
            }
        });
        Server {
            endpoint,
            requests,
            maximum_active,
            stop,
            task: Some(task),
        }
    }
    fn client(server: &Server) -> AniListClient {
        AniListClient::new(&server.endpoint, Duration::from_secs(2)).unwrap()
    }
    const QUERY: &str = "query Catalog($id:Int!){Media(id:$id){id}}";
    fn variables() -> Value {
        serde_json::json!({"id": 178788})
    }

    #[test]
    fn returns_data_and_preserves_request_variables() {
        let server = server(vec![Response::json(
            "200 OK",
            r#"{"data":{"Media":{"id":178788}}}"#,
        )]);
        let value =
            tauri::async_runtime::block_on(client(&server).query(QUERY, variables())).unwrap();
        assert_eq!(value, serde_json::json!({"Media":{"id":178788}}));
        assert_eq!(server.requests.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn disabled_service_uses_shared_cooldown_without_second_request() {
        let server = server(vec![Response::json(
            "403 Forbidden",
            r#"{"errors":[{"message":"The AniList API has been temporarily disabled due to severe stability issues."}]}"#,
        )]);
        let client = client(&server);
        tauri::async_runtime::block_on(async {
            let first = client.query(QUERY, variables()).await.unwrap_err();
            let second = client
                .query("query Another{Page{media{id}}}", Value::Null)
                .await
                .unwrap_err();
            assert!(first.starts_with("AniList indisponível (HTTP 403). O serviço de catálogo está temporariamente fora do ar."));
            assert_eq!(first, second);
            assert!(is_unavailable(&first));
        });
        assert_eq!(server.requests.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn generic_forbidden_response_is_operational_unavailability() {
        let server = server(vec![Response::json(
            "403 Forbidden",
            "<html>Blocked</html>",
        )]);
        let error =
            tauri::async_runtime::block_on(client(&server).query(QUERY, variables())).unwrap_err();
        assert!(is_unavailable(&error));
        assert!(error.contains("nesta conexão"));
    }
    #[test]
    fn rate_limit_uses_bounded_retry_after_and_suppresses_followups() {
        let mut response = Response::json("429 Too Many Requests", "{}");
        response.retry_after = Some("120");
        let server = server(vec![response]);
        let client = client(&server);
        tauri::async_runtime::block_on(async {
            let first = client.query(QUERY, variables()).await.unwrap_err();
            assert!(is_unavailable(&first));
            assert!(first.contains("HTTP 429"));
            assert_eq!(client.query(QUERY, variables()).await.unwrap_err(), first);
        });
        assert_eq!(server.requests.load(Ordering::SeqCst), 1);
        assert_eq!(retry_after(Some("99999")), Duration::from_secs(300));
        assert_eq!(retry_after(Some("0")), Duration::from_secs(1));
        assert_eq!(
            retry_after(Some("Wed, 21 Oct 2026 20:00:00 GMT")),
            Duration::from_secs(60)
        );
    }
    #[test]
    fn server_errors_cool_down_but_not_invalid_queries_or_ids() {
        for status in ["400 Bad Request", "404 Not Found"] {
            let server = server(vec![
                Response::json(status, "{}"),
                Response::json("200 OK", r#"{"data":{"Media":{"id":1}}}"#),
            ]);
            let client = client(&server);
            tauri::async_runtime::block_on(async {
                let error = client.query(QUERY, variables()).await.unwrap_err();
                assert!(!is_unavailable(&error));
                assert!(client.query(QUERY, variables()).await.is_ok());
            });
            assert_eq!(server.requests.load(Ordering::SeqCst), 2);
        }
        let server = server(vec![Response::json("503 Service Unavailable", "{}")]);
        let client = client(&server);
        tauri::async_runtime::block_on(async {
            assert!(is_unavailable(
                &client.query(QUERY, variables()).await.unwrap_err()
            ));
            assert!(client.query(QUERY, variables()).await.is_err());
        });
        assert_eq!(server.requests.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn graphql_errors_missing_data_and_invalid_json_are_not_outages() {
        let server = server(vec![
            Response::json(
                "200 OK",
                r#"{"errors":[{"message":"Cannot query field unknown on type Media"}]}"#,
            ),
            Response::json("200 OK", r#"{"data":null}"#),
            Response::json("200 OK", "not json"),
            Response::json("200 OK", r#"{"data":{"Media":null},"errors":[]}"#),
        ]);
        let client = client(&server);
        tauri::async_runtime::block_on(async {
            let graphql = client.query(QUERY, variables()).await.unwrap_err();
            assert!(graphql.contains("Cannot query field"));
            assert!(!is_unavailable(&graphql));
            let missing = client.query(QUERY, variables()).await.unwrap_err();
            assert_eq!(missing, "AniList não retornou dados");
            assert!(!is_unavailable(&missing));
            assert!(!is_unavailable(
                &client.query(QUERY, variables()).await.unwrap_err()
            ));
            assert_eq!(
                client.query(QUERY, variables()).await.unwrap(),
                serde_json::json!({"Media":null})
            );
        });
        assert_eq!(server.requests.load(Ordering::SeqCst), 4);
    }
    #[test]
    fn non_read_only_operations_are_rejected_before_network() {
        let server = server(vec![]);
        let client = client(&server);
        tauri::async_runtime::block_on(async {
            for query in [
                "mutation{SaveMediaListEntry{id}}",
                "{Media{id}}",
                "query X{mutation}",
            ] {
                let error = client.query(query, Value::Null).await.unwrap_err();
                assert!(!is_unavailable(&error));
                assert_eq!(error, "Somente consultas de catálogo são permitidas");
            }
        });
        assert_eq!(server.requests.load(Ordering::SeqCst), 0);
    }
    #[test]
    fn timeout_is_operational_and_followup_does_not_reconnect() {
        let mut response = Response::json("200 OK", r#"{"data":{"Media":{"id":1}}}"#);
        response.delay = Duration::from_millis(300);
        let server = server(vec![response]);
        let client = AniListClient::new(&server.endpoint, Duration::from_millis(150)).unwrap();
        tauri::async_runtime::block_on(async {
            let first = client.query(QUERY, variables()).await.unwrap_err();
            assert!(is_unavailable(&first));
            assert_eq!(client.query(QUERY, variables()).await.unwrap_err(), first);
        });
        assert_eq!(server.requests.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn concurrency_is_limited_to_two_and_queued_calls_observe_cooldown() {
        let mut responses = Vec::new();
        for _ in 0..2 {
            let mut response = Response::json("503 Service Unavailable", "{}");
            response.delay = Duration::from_millis(80);
            responses.push(response);
        }
        let server = server(responses);
        let client = Arc::new(client(&server));
        tauri::async_runtime::block_on(async {
            let mut tasks = tokio::task::JoinSet::new();
            for _ in 0..8 {
                let client = client.clone();
                tasks.spawn(async move { client.query(QUERY, variables()).await });
            }
            while let Some(task) = tasks.join_next().await {
                assert!(is_unavailable(&task.unwrap().unwrap_err()));
            }
        });
        assert_eq!(server.requests.load(Ordering::SeqCst), 2);
        assert_eq!(server.maximum_active.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn expired_cooldown_allows_recovery() {
        let server = server(vec![Response::json(
            "200 OK",
            r#"{"data":{"Media":{"id":1}}}"#,
        )]);
        let client = client(&server);
        *client.cooldown.lock().unwrap() = Some(Cooldown {
            until: Instant::now() - Duration::from_secs(1),
            message: "expired".into(),
        });
        assert!(tauri::async_runtime::block_on(client.query(QUERY, variables())).is_ok());
        assert_eq!(server.requests.load(Ordering::SeqCst), 1);
    }
}
