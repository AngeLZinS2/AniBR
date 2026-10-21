use serde_json::{json, Value};

/// A movie is one work, not episode 1 of an IMDb series. The UI's 1/1
/// coordinates are bookkeeping and must never become an IMDb episode ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieIdentity {
    pub canonical_id: String,
    pub imdb_id: Option<String>,
    pub title: String,
    /// Canonical metadata runtime in seconds, never the duration of a played source.
    pub duration_seconds: Option<u64>,
}

/// Kitsu's public runtime is an explicitly unit-bearing string (for example
/// "155 min"). Bare numbers and source/stream labels are not runtime evidence.
pub fn runtime_seconds(meta: &Value) -> Option<u64> {
    let text = meta.get("runtime")?.as_str()?.trim();
    static RUNTIME: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let pattern = RUNTIME.get_or_init(|| regex::Regex::new(
        r"(?i)^\s*(?:(\d{1,2})\s*(?:h|hr|hours?)\s*)?(?:(\d{1,4})\s*(?:min|mins|minutes?)\s*)?$"
    ).unwrap());
    let captures = pattern.captures(text)?;
    let hours = captures.get(1).map(|value| value.as_str().parse::<u64>()).transpose().ok()?.unwrap_or(0);
    let minutes = captures.get(2).map(|value| value.as_str().parse::<u64>()).transpose().ok()?.unwrap_or(0);
    let seconds = hours.checked_mul(3600)?.checked_add(minutes.checked_mul(60)?)?;
    (seconds > 0 && seconds <= 24 * 3600).then_some(seconds)
}

fn is_canonical_id(id: &str) -> bool {
    id.strip_prefix("kitsu:")
        .map(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
        .unwrap_or(false)
}

fn canonical_request(movie_id: &str) -> Result<&str, String> {
    if is_canonical_id(movie_id) {
        return Ok(movie_id);
    }
    // A few metadata providers model their explicitly typed movie as one video
    // with a :1 suffix. This is only an alias of the movie, never a series.
    if let Some(canonical) = movie_id.strip_suffix(":1") {
        if is_canonical_id(canonical) {
            return Ok(canonical);
        }
    }
    Err("Identificador de filme Kitsu inválido".into())
}

fn imdb_id(value: Option<&Value>) -> Result<Option<String>, String> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let id = value
        .as_str()
        .ok_or("Identificador IMDb inválido no filme")?;
    if !id
        .strip_prefix("tt")
        .map(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
        .unwrap_or(false)
    {
        return Err("Identificador IMDb inválido no filme".into());
    }
    Ok(Some(id.to_owned()))
}

fn single_coordinate(video: &Value, key: &str) -> Result<(), String> {
    if let Some(coordinate) = video.get(key) {
        if coordinate.as_f64() != Some(1.0) {
            return Err("A fonte retornou coordenadas de série para um filme".into());
        }
    }
    Ok(())
}

fn movie_metadata(meta: &Value, canonical_id: &str) -> Result<(MovieIdentity, Value), String> {
    if !is_canonical_id(canonical_id) {
        return Err("Identificador canônico de filme Kitsu inválido".into());
    }
    // A bare Kitsu ID can also identify a series. Only the explicit metadata
    // resource type authorizes the single-video movie contract.
    if meta.get("type").and_then(Value::as_str) != Some("movie") {
        return Err("Os metadados não identificam esta obra como filme".into());
    }
    if meta.get("id").and_then(Value::as_str) != Some(canonical_id) {
        return Err("Os metadados do filme pertencem a outra obra".into());
    }
    let title = meta
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .ok_or("Filme sem título verificável nos metadados")?
        .to_owned();
    let root_imdb = imdb_id(meta.get("imdb_id"))?;
    let entries = match meta.get("videos") {
        None => Vec::new(),
        Some(Value::Array(entries)) => entries.clone(),
        Some(_) => return Err("A fonte retornou uma lista de vídeos de filme inválida".into()),
    };
    let mut selected: Option<Value> = None;
    let mut selected_imdb = root_imdb.clone();
    for mut video in entries {
        if !video.is_object() {
            return Err("A fonte retornou um vídeo de filme inválido".into());
        }
        let id = video
            .get("id")
            .and_then(Value::as_str)
            .ok_or("Filme sem identificador de vídeo verificável")?;
        if canonical_request(id)? != canonical_id {
            return Err("A fonte retornou vídeos de outra obra para o filme".into());
        }
        single_coordinate(&video, "season")?;
        single_coordinate(&video, "episode")?;
        let video_imdb = imdb_id(video.get("imdb_id"))?;
        if root_imdb
            .as_ref()
            .zip(video_imdb.as_ref())
            .map(|(root, video)| root != video)
            .unwrap_or(false)
        {
            return Err("A conversão do filme retornou IDs IMDb diferentes".into());
        }
        // Normalize only equivalent identity/bookkeeping fields before comparing
        // duplicates. Conflicting titles, URLs, IMDb IDs or other video metadata
        // remain ambiguous; do not pick the first entry by list position.
        video["id"] = Value::from(canonical_id);
        video["season"] = Value::from(1);
        video["episode"] = Value::from(1);
        if let Some(previous) = selected.as_ref() {
            if previous != &video {
                return Err("A fonte retornou vídeos conflitantes para o mesmo filme".into());
            }
            continue;
        }
        selected_imdb = video_imdb.or_else(|| root_imdb.clone());
        selected = Some(video);
    }
    // The Stremio movie contract omits videos for a single-video movie. Empty
    // arrays have the same meaning. Synthesize only after type and owner checks.
    let mut video = selected.unwrap_or_else(|| json!({ "id": canonical_id }));
    video["id"] = Value::from(canonical_id);
    video["title"] = Value::from(title.clone());
    video["season"] = Value::from(1);
    video["episode"] = Value::from(1);
    video["is_movie"] = Value::from(true);
    video["duration"] = Value::from(runtime_seconds(meta).unwrap_or(0));
    if let Some(id) = selected_imdb.as_ref() {
        video["imdb_id"] = Value::from(id.clone());
    }
    Ok((
        MovieIdentity {
            canonical_id: canonical_id.to_owned(),
            imdb_id: selected_imdb,
            title,
            duration_seconds: runtime_seconds(meta),
        },
        video,
    ))
}

/// Return the one canonical playback entry for an explicitly typed Kitsu movie.
/// IMDb season/episode fields are intentionally ignored: movie providers may
/// carry placeholder 1/1 values, but the stream identifier is the bare IMDb ID.
pub fn videos(meta: &Value, canonical_id: &str) -> Result<Vec<Value>, String> {
    movie_metadata(meta, canonical_id).map(|(_, video)| vec![video])
}

pub fn from_metadata(
    meta: &Value,
    movie_id: &str,
    season: i64,
    episode: f64,
) -> Result<MovieIdentity, String> {
    if season != 1 || episode != 1.0 {
        return Err(
            "Filmes possuem uma única entrada de reprodução, sem temporada episódica".into(),
        );
    }
    let canonical = canonical_request(movie_id)?;
    movie_metadata(meta, canonical).map(|(identity, _)| identity)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movie(id: &str, imdb: Option<&str>, name: &str) -> Value {
        let mut meta = json!({ "id": id, "type": "movie", "name": name });
        if let Some(imdb) = imdb {
            meta["imdb_id"] = json!(imdb);
        }
        meta
    }

    #[test]
    fn known_movie_metadata_keep_bare_imdb_identity_and_real_title() {
        for (canonical, imdb, title) in [
            (
                "kitsu:49001",
                "tt32820897",
                "Demon Slayer: Kimetsu no Yaiba Infinity Castle",
            ),
            ("kitsu:11614", "tt5311514", "Your Name."),
            ("kitsu:176", "tt0245429", "Spirited Away"),
        ] {
            let meta = movie(canonical, Some(imdb), title);
            let identity = from_metadata(&meta, canonical, 1, 1.0).unwrap();
            assert_eq!(identity.canonical_id, canonical);
            assert_eq!(identity.imdb_id.as_deref(), Some(imdb));
            assert_eq!(identity.title, title);
            let entries = videos(&meta, canonical).unwrap();
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0]["id"], canonical);
            assert_eq!(entries[0]["title"], title);
            assert_eq!(entries[0]["season"], 1);
            assert_eq!(entries[0]["episode"], 1);
            assert_eq!(entries[0]["is_movie"], true);
        }
    }

    #[test]
    fn canonical_runtime_requires_units_and_is_carried_to_playback_entry() {
        let mut meta = movie("kitsu:49001", Some("tt32820897"), "Infinity Castle");
        for (runtime, expected) in [("155 min", 9300), ("2h 35min", 9300), ("106 minutes", 6360), ("1 hour", 3600), ("12 min", 720)] {
            meta["runtime"] = json!(runtime);
            assert_eq!(runtime_seconds(&meta), Some(expected));
            assert_eq!(from_metadata(&meta, "kitsu:49001", 1, 1.0).unwrap().duration_seconds, Some(expected));
            assert_eq!(videos(&meta, "kitsu:49001").unwrap()[0]["duration"], expected);
        }
        for runtime in [json!(155), json!("155"), json!(""), json!("0 min"), json!("unknown"), json!("155 min extra"), json!("NaN min"), json!("9999 min"), json!(null)] {
            meta["runtime"] = runtime;
            assert_eq!(runtime_seconds(&meta), None);
            assert_eq!(videos(&meta, "kitsu:49001").unwrap()[0]["duration"], 0);
        }
        meta.as_object_mut().unwrap().remove("runtime");
        assert_eq!(runtime_seconds(&meta), None);
    }

    #[test]
    fn movie_without_imdb_remains_a_valid_canonical_kitsu_movie() {
        let meta = movie("kitsu:176", None, "Spirited Away");
        let identity = from_metadata(&meta, "kitsu:176", 1, 1.0).unwrap();
        assert_eq!(identity.imdb_id, None);
        assert_eq!(videos(&meta, "kitsu:176").unwrap()[0]["id"], "kitsu:176");
    }

    #[test]
    fn only_explicit_movie_type_authorizes_bare_or_single_video_ids() {
        for metadata_type in [None, Some("series"), Some("anime"), Some("Movie")] {
            let mut meta = movie("kitsu:176", Some("tt0245429"), "Spirited Away");
            if let Some(metadata_type) = metadata_type {
                meta["type"] = json!(metadata_type);
            } else {
                meta.as_object_mut().unwrap().remove("type");
            }
            for requested in ["kitsu:176", "kitsu:176:1"] {
                assert!(from_metadata(&meta, requested, 1, 1.0).is_err());
            }
            assert!(videos(&meta, "kitsu:176").is_err());
        }
    }

    #[test]
    fn rejects_another_owner_and_noncanonical_movie_ids() {
        let meta = movie("kitsu:176", Some("tt0245429"), "Spirited Away");
        assert!(from_metadata(&meta, "kitsu:11614", 1, 1.0).is_err());
        for requested in [
            "kitsu:",
            "kitsu:abc",
            "kitsu:176:2",
            "kitsu:176:1:1",
            "tt0245429",
            "kitsu:176:01",
        ] {
            assert!(from_metadata(&meta, requested, 1, 1.0).is_err());
        }
        assert!(videos(&meta, "kitsu:176:1").is_err());
    }

    #[test]
    fn normalizes_explicit_single_video_alias_and_overrides_episode_placeholder_title() {
        let mut meta = movie("kitsu:176", Some("tt0245429"), "Spirited Away");
        meta["videos"] = json!([{
            "id": "kitsu:176:1", "title": "Episode 1", "season": 1, "episode": 1,
            "imdbSeason": 3, "imdbEpisode": 10, "thumbnail": "https://example.org/still.jpg"
        }]);
        let identity = from_metadata(&meta, "kitsu:176:1", 1, 1.0).unwrap();
        assert_eq!(identity.canonical_id, "kitsu:176");
        assert_eq!(identity.imdb_id.as_deref(), Some("tt0245429"));
        let entries = videos(&meta, "kitsu:176").unwrap();
        assert_eq!(entries[0]["id"], "kitsu:176");
        assert_eq!(entries[0]["title"], "Spirited Away");
        assert_eq!(entries[0]["thumbnail"], "https://example.org/still.jpg");
    }

    #[test]
    fn accepts_exact_video_imdb_only_and_rejects_root_video_imdb_conflicts() {
        let mut meta = movie("kitsu:176", None, "Spirited Away");
        meta["videos"] = json!([{ "id": "kitsu:176", "imdb_id": "tt0245429" }]);
        assert_eq!(
            from_metadata(&meta, "kitsu:176", 1, 1.0)
                .unwrap()
                .imdb_id
                .as_deref(),
            Some("tt0245429")
        );
        meta["imdb_id"] = json!("tt5311514");
        assert!(from_metadata(&meta, "kitsu:176", 1, 1.0).is_err());
        assert!(videos(&meta, "kitsu:176").is_err());
    }

    #[test]
    fn rejects_unrelated_and_ambiguous_video_lists() {
        let base = movie("kitsu:176", Some("tt0245429"), "Spirited Away");
        for invalid_entries in [
            json!([{ "id": "kitsu:11614" }]),
            json!([{ "id": "kitsu:176" }, { "id": "kitsu:176:2" }]),
            json!([{ "id": "kitsu:176", "title": "First" }, { "id": "kitsu:176", "title": "Second" }]),
            json!([{ "id": "kitsu:176", "imdb_id": "tt0245429" }, { "id": "kitsu:176" }]),
            json!([{ "id": "kitsu:176", "url": "https://example.org/a" }, { "id": "kitsu:176", "url": "https://example.org/b" }]),
            json!([{ "id": "tt0245429" }]),
            json!([{}]),
            json!([null]),
            json!({}),
            json!(null),
        ] {
            let mut meta = base.clone();
            meta["videos"] = invalid_entries;
            assert!(videos(&meta, "kitsu:176").is_err(), "accepted {meta}");
            assert!(from_metadata(&meta, "kitsu:176", 1, 1.0).is_err());
        }
    }

    #[test]
    fn deduplicates_identical_canonical_aliases_and_handles_empty_videos() {
        let mut meta = movie("kitsu:176", Some("tt0245429"), "Spirited Away");
        meta["videos"] = json!([
            { "id": "kitsu:176", "title": "Spirited Away" },
            { "id": "kitsu:176:1", "title": "Spirited Away", "season": 1, "episode": 1 }
        ]);
        assert_eq!(videos(&meta, "kitsu:176").unwrap().len(), 1);
        meta["videos"] = json!([]);
        assert_eq!(
            videos(&meta, "kitsu:176").unwrap()[0]["title"],
            "Spirited Away"
        );
    }

    #[test]
    fn rejects_non_single_movie_coordinates_without_rounding() {
        let mut meta = movie("kitsu:176", Some("tt0245429"), "Spirited Away");
        for (season, episode) in [
            (0, 1.0),
            (2, 1.0),
            (1, 0.0),
            (1, 1.5),
            (1, f64::NAN),
            (1, f64::INFINITY),
        ] {
            assert!(from_metadata(&meta, "kitsu:176", season, episode).is_err());
        }
        for invalid_video in [
            json!({ "id": "kitsu:176", "season": 2 }),
            json!({ "id": "kitsu:176", "episode": 2 }),
            json!({ "id": "kitsu:176", "episode": 1.5 }),
            json!({ "id": "kitsu:176", "episode": "1" }),
            json!({ "id": "kitsu:176", "season": null }),
        ] {
            meta["videos"] = json!([invalid_video]);
            assert!(videos(&meta, "kitsu:176").is_err());
        }
    }

    #[test]
    fn rejects_invalid_imdb_ids_and_missing_real_movie_title() {
        let base = movie("kitsu:176", Some("tt0245429"), "Spirited Away");
        for invalid_imdb in [
            json!("tt"),
            json!("tmdb:129"),
            json!("tt0245429:1:1"),
            json!(42),
            json!(""),
        ] {
            let mut meta = base.clone();
            meta["imdb_id"] = invalid_imdb.clone();
            assert!(videos(&meta, "kitsu:176").is_err());
            meta.as_object_mut().unwrap().remove("imdb_id");
            meta["videos"] = json!([{ "id": "kitsu:176", "imdb_id": invalid_imdb }]);
            assert!(videos(&meta, "kitsu:176").is_err());
        }
        for invalid_title in [json!(null), json!(""), json!("  "), json!(1)] {
            let mut meta = base.clone();
            meta["name"] = invalid_title;
            assert!(videos(&meta, "kitsu:176").is_err());
        }
    }
}
