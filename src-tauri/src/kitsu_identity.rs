//! Identity recovery uses exact catalog cross-links, never a title search.
use crate::stream_identity::SeasonIdentity;
use reqwest::Client;
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

const API: &str = "https://kitsu.io/api/edge";
const TTL: Duration = Duration::from_secs(3600);
const MAX_JSON: usize = 2 * 1024 * 1024;

type Timed<T> = (Instant, T);
static CANONICAL_IDS: OnceLock<Mutex<HashMap<String, Timed<String>>>> = OnceLock::new();
static IDENTITIES: OnceLock<Mutex<HashMap<String, Timed<SeasonIdentity>>>> = OnceLock::new();

fn catalog_number<'a>(id: &'a str, prefix: &str) -> Result<&'a str, String> {
    let number = id
        .strip_prefix(prefix)
        .ok_or("Identificador de catálogo inválido")?;
    if number
        .parse::<u64>()
        .ok()
        .filter(|value| *value > 0 && value.to_string() == number)
        .is_none()
    {
        return Err("Identificador de catálogo inválido".into());
    }
    Ok(number)
}

fn client() -> Result<Client, String> {
    static HTTP: OnceLock<Client> = OnceLock::new();
    if let Some(http) = HTTP.get() {
        return Ok(http.clone());
    }
    let http = Client::builder()
        .user_agent("Mozilla/5.0 AniBR")
        .default_headers({
            let mut headers = reqwest::header::HeaderMap::new();
            headers.insert(
                reqwest::header::ACCEPT,
                reqwest::header::HeaderValue::from_static("application/vnd.api+json"),
            );
            headers
        })
        .redirect(reqwest::redirect::Policy::limited(3))
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|_| "Não foi possível iniciar a consulta de identidade Kitsu")?;
    let _ = HTTP.set(http.clone());
    Ok(http)
}

async fn document(request: reqwest::RequestBuilder) -> Result<Value, String> {
    let mut response = request
        .send()
        .await
        .map_err(|_| "Não foi possível consultar a identidade no Kitsu. Tente novamente.")?
        .error_for_status()
        .map_err(|_| "A conferência de identidade Kitsu está indisponível")?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Resposta de identidade Kitsu incompleta")?
    {
        if bytes.len().saturating_add(chunk.len()) > MAX_JSON {
            return Err("Resposta de identidade Kitsu excedeu o limite permitido".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| "Resposta de identidade Kitsu inválida".into())
}

fn mapping_owner(document: &Value, expected: &str) -> Result<String, String> {
    let entries = document
        .get("data")
        .and_then(Value::as_array)
        .ok_or("O Kitsu não retornou uma lista de identificadores válida")?;
    // A partial or paginated response cannot establish a unique mapping.
    if entries.len() != 1
        || document.pointer("/meta/count").and_then(Value::as_u64) != Some(1)
        || !document
            .pointer("/links/next")
            .map(Value::is_null)
            .unwrap_or(true)
    {
        return Err("O Kitsu não confirmou uma identificação única para esta obra".into());
    }
    let mapping = &entries[0];
    if mapping.get("type").and_then(Value::as_str) != Some("mappings")
        || mapping
            .pointer("/attributes/externalSite")
            .and_then(Value::as_str)
            != Some("anilist/anime")
        || mapping
            .pointer("/attributes/externalId")
            .and_then(Value::as_str)
            != Some(expected)
    {
        return Err("O vínculo Kitsu não pertence ao identificador AniList solicitado".into());
    }
    let owner = mapping
        .pointer("/relationships/item/data")
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("anime"))
        .and_then(|item| item.get("id"))
        .and_then(Value::as_str)
        .ok_or("O vínculo Kitsu não informou o proprietário do anime")?;
    let canonical = format!("kitsu:{owner}");
    catalog_number(&canonical, "kitsu:")?;
    Ok(canonical)
}

async fn canonical_at(http: &Client, base: &str, anime_id: &str) -> Result<String, String> {
    let expected = catalog_number(anime_id, "anilist:")?;
    let value = document(
        http.get(format!("{}/mappings", base.trim_end_matches('/')))
            .query(&[
                ("filter[externalSite]", "anilist/anime"),
                ("filter[externalId]", expected),
                ("include", "item"),
            ]),
    )
    .await?;
    mapping_owner(&value, expected)
}

/// Resolve only the unique Kitsu resource explicitly linked to this AniList ID.
pub async fn canonical_id(anime_id: &str) -> Result<String, String> {
    catalog_number(anime_id, "anilist:")?;
    let cache = CANONICAL_IDS.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(id) = cache.lock().ok().and_then(|items| {
        items
            .get(anime_id)
            .filter(|(time, _)| time.elapsed() < TTL)
            .map(|(_, id)| id.clone())
    }) {
        return Ok(id);
    }
    let canonical = canonical_at(&client()?, API, anime_id).await?;
    if let Ok(mut items) = cache.lock() {
        if items.len() >= 1024 {
            items.retain(|_, (time, _)| time.elapsed() < TTL);
        }
        items.insert(anime_id.into(), (Instant::now(), canonical.clone()));
    }
    Ok(canonical)
}

fn owned_resource<'a>(document: &'a Value, canonical: &str) -> Result<&'a Value, String> {
    let owner = catalog_number(canonical, "kitsu:")?;
    let resource = document
        .get("data")
        .ok_or("O Kitsu não retornou os metadados da obra")?;
    if resource.get("type").and_then(Value::as_str) != Some("anime")
        || resource.get("id").and_then(Value::as_str) != Some(owner)
    {
        return Err("Os metadados Kitsu pertencem a outra obra".into());
    }
    Ok(resource)
}

async fn identity_at(http: &Client, base: &str, canonical: &str) -> Result<SeasonIdentity, String> {
    let owner = catalog_number(canonical, "kitsu:")?;
    let url = format!("{}/anime/{owner}", base.trim_end_matches('/'));
    let resource = document(http.get(&url)).await?;
    let resource = owned_resource(&resource, canonical)?;
    // The resource owner remains verified if only relations are unavailable.
    // from_kitsu will then retain unknown-prequel semantics conservatively.
    let relations = document(
        http.get(format!("{url}/media-relationships"))
            .query(&[("include", "destination"), ("page[limit]", "20")]),
    )
    .await
    .ok();
    SeasonIdentity::from_kitsu(resource, relations.as_ref())
}

/// Verify both owners before using Kitsu aliases and relationship evidence.
pub async fn season_identity(anime_id: &str, canonical: &str) -> Result<SeasonIdentity, String> {
    catalog_number(canonical, "kitsu:")?;
    if canonical_id(anime_id).await? != canonical {
        return Err("A fonte retornou outra temporada; reprodução bloqueada para evitar episódios incorretos".into());
    }
    let key = format!("{anime_id}|{canonical}");
    let cache = IDENTITIES.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(identity) = cache.lock().ok().and_then(|items| {
        items
            .get(&key)
            .filter(|(time, _)| time.elapsed() < TTL)
            .map(|(_, identity)| identity.clone())
    }) {
        return Ok(identity);
    }
    let identity = identity_at(&client()?, API, canonical).await?;
    if let Ok(mut items) = cache.lock() {
        if items.len() >= 1024 {
            items.retain(|_, (time, _)| time.elapsed() < TTL);
        }
        items.insert(key, (Instant::now(), identity.clone()));
    }
    Ok(identity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn mapping() -> Value {
        json!({"data":[{"type":"mappings","attributes":{"externalSite":"anilist/anime","externalId":"21459"},"relationships":{"item":{"data":{"type":"anime","id":"11469"}}}}],"meta":{"count":1},"links":{}})
    }
    fn resource() -> Value {
        json!({"data":{"type":"anime","id":"11469","attributes":{"subtype":"TV","canonicalTitle":"Boku no Hero Academia","titles":{"en":"My Hero Academia","en_jp":"Boku no Hero Academia"}}}})
    }
    #[test]
    fn exact_crosslink_resolves_owner_and_never_infers_from_titles_or_mal() {
        assert_eq!(mapping_owner(&mapping(), "21459").unwrap(), "kitsu:11469");
        for (path, value) in [
            (
                "/data/0/attributes/externalSite",
                json!("myanimelist/anime"),
            ),
            ("/data/0/attributes/externalId", json!("100166")),
            ("/data/0/relationships/item/data/type", json!("manga")),
            ("/data/0/relationships/item/data/id", json!("11469:1")),
            ("/data/0/relationships/item/data/id", json!("0")),
            ("/data/0/type", json!("anime")),
        ] {
            let mut fixture = mapping();
            *fixture.pointer_mut(path).unwrap() = value;
            assert!(mapping_owner(&fixture, "21459").is_err(), "{path}");
        }
    }
    #[test]
    fn ambiguous_partial_or_paginated_crosslinks_do_not_authorize_a_part() {
        let mut duplicate = mapping();
        duplicate["data"]
            .as_array_mut()
            .unwrap()
            .push(mapping()["data"][0].clone());
        duplicate["meta"]["count"] = json!(2);
        assert!(mapping_owner(&duplicate, "21459").is_err());
        let mut paged = mapping();
        paged["links"]["next"] = json!("https://kitsu.io/next");
        assert!(mapping_owner(&paged, "21459").is_err());
        let mut incomplete = mapping();
        incomplete["meta"]["count"] = json!(3);
        assert!(mapping_owner(&incomplete, "21459").is_err());
        let mut missing = mapping();
        missing.as_object_mut().unwrap().remove("meta");
        assert!(mapping_owner(&missing, "21459").is_err());
    }
    #[test]
    fn resource_owner_must_match_the_exact_canonical_part() {
        assert!(owned_resource(&resource(), "kitsu:11469").is_ok());
        assert!(owned_resource(&resource(), "kitsu:13503").is_err());
        assert!(owned_resource(&resource(), "kitsu:11469:1").is_err());
        assert!(owned_resource(
            &json!({"data":{"type":"manga","id":"11469"}}),
            "kitsu:11469"
        )
        .is_err());
    }
    #[test]
    fn local_http_identity_recovery_uses_verified_resource_and_conservative_relations() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for step in 0..3 {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut bytes = [0; 8192];
                let count = socket.read(&mut bytes).unwrap();
                let request = String::from_utf8_lossy(&bytes[..count]);
                let (status, body) = match step {
                    0 => {
                        assert!(request.starts_with("GET /mappings?"));
                        assert!(request.contains("filter%5BexternalId%5D=21459"));
                        assert!(request.contains("filter%5BexternalSite%5D=anilist%2Fanime"));
                        ("200 OK", mapping().to_string())
                    }
                    1 => {
                        assert!(request.starts_with("GET /anime/11469 "));
                        ("200 OK", resource().to_string())
                    }
                    _ => {
                        assert!(request.starts_with("GET /anime/11469/media-relationships?"));
                        ("503 Service Unavailable", "{}".into())
                    }
                };
                write!(socket, "HTTP/1.1 {status}\r\nContent-Type: application/vnd.api+json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            }
        });
        tauri::async_runtime::block_on(async {
            let http = client().unwrap();
            let canonical = canonical_at(&http, &base, "anilist:21459").await.unwrap();
            assert_eq!(canonical, "kitsu:11469");
            let identity = identity_at(&http, &base, &canonical).await.unwrap();
            assert!(!identity.is_movie);
            assert!(
                identity.has_prequel,
                "Missing relations must not enable first-part fallback"
            );
        });
        server.join().unwrap();
    }
}
