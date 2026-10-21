//! Bounded duration evidence for rejecting obvious content mismatches.
//! A matching duration is not proof of the work's identity.
use crate::models::StreamSource;
use reqwest::{Client, StatusCode, Url};
use std::{sync::OnceLock, time::Duration};

const RESPONSE_LIMIT: usize = 512 * 1024;
const MP4_WINDOW: u64 = 64 * 1024;
const MAX_MP4_READS: usize = 4;
const PROBE_TIMEOUT: Duration = Duration::from_secs(6);

/// Unknown or invalid durations never become evidence against a source.
pub fn contradicts(expected_seconds: u64, actual_seconds: f64) -> bool {
    if expected_seconds == 0 || !actual_seconds.is_finite() || actual_seconds <= 0.0 {
        return false;
    }
    let expected = expected_seconds as f64;
    (expected - actual_seconds).abs() > 120.0_f64.max(expected * 0.25)
}

fn client() -> Option<&'static Client> {
    static HTTP: OnceLock<Option<Client>> = OnceLock::new();
    HTTP.get_or_init(|| {
        Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AniBR")
            .redirect(reqwest::redirect::Policy::limited(4))
            .connect_timeout(Duration::from_secs(3))
            .timeout(PROBE_TIMEOUT)
            .build()
            .ok()
    })
    .as_ref()
}

/// Read only playlists or small MP4 metadata ranges. Torrents and unsupported
/// containers return unknown; no media download or external binary is used.
pub async fn probe(source: &StreamSource) -> Option<f64> {
    if source.format.eq_ignore_ascii_case("torrent") {
        return None;
    }
    tokio::time::timeout(PROBE_TIMEOUT, probe_url(&source.url))
        .await
        .ok()
        .flatten()
}

#[derive(Debug, Clone, Copy)]
struct ContentRange {
    start: u64,
    end: u64,
    total: u64,
}

fn content_range(value: &str) -> Option<ContentRange> {
    let (range, total) = value.trim().strip_prefix("bytes ")?.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let result = ContentRange {
        start: start.parse().ok()?,
        end: end.parse().ok()?,
        total: total.parse().ok()?,
    };
    (result.start <= result.end && result.end < result.total).then_some(result)
}

struct Read {
    url: Url,
    bytes: Vec<u8>,
    range: Option<ContentRange>,
}
impl Read {
    fn entire_resource(&self) -> bool {
        self.range
            .map(|range| range.start == 0 && range.end.checked_add(1) == Some(range.total))
            .unwrap_or(true)
    }
}

async fn read_range(http: &Client, url: &Url, start: u64, end: u64) -> Option<Read> {
    if !matches!(url.scheme(), "http" | "https") || start > end {
        return None;
    }
    let mut response = http
        .get(url.clone())
        .header("Range", format!("bytes={start}-{end}"))
        .header("Accept-Encoding", "identity")
        .send()
        .await
        .ok()?;
    let range = match response.status() {
        StatusCode::OK if start == 0 => None,
        StatusCode::PARTIAL_CONTENT => {
            let range = content_range(response.headers().get("content-range")?.to_str().ok()?)?;
            if range.start != start || range.end > end {
                return None;
            }
            Some(range)
        }
        _ => return None,
    };
    if response
        .content_length()
        .is_some_and(|length| length > RESPONSE_LIMIT as u64)
    {
        return None;
    }
    let effective = response.url().clone();
    if !matches!(effective.scheme(), "http" | "https") {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if chunk.len() > RESPONSE_LIMIT.checked_sub(bytes.len())? {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    if let Some(range) = range {
        if bytes.len() as u64 != range.end.checked_sub(range.start)?.checked_add(1)? {
            return None;
        }
    }
    Some(Read {
        url: effective,
        bytes,
        range,
    })
}

#[derive(Debug, PartialEq)]
enum Playlist {
    Master(String),
    Vod(f64),
}

fn playlist(bytes: &[u8]) -> Option<Playlist> {
    let text = std::str::from_utf8(bytes)
        .ok()?
        .trim_start_matches('\u{feff}')
        .trim_start();
    let lines = text.lines().map(str::trim).collect::<Vec<_>>();
    if lines.first().copied() != Some("#EXTM3U") {
        return None;
    }
    if lines.iter().any(|line| line.starts_with("#EXTINF:")) {
        if !lines.contains(&"#EXT-X-ENDLIST") {
            return None;
        }
        let mut pending = None;
        let mut sum = 0.0;
        let mut count = 0;
        for line in lines {
            if let Some(value) = line.strip_prefix("#EXTINF:") {
                if pending.is_some() {
                    return None;
                }
                let duration = value.split(',').next()?.trim().parse::<f64>().ok()?;
                if !duration.is_finite() || duration <= 0.0 {
                    return None;
                }
                pending = Some(duration);
            } else if !line.is_empty() && !line.starts_with('#') {
                sum += pending.take()?;
                count += 1;
                if !sum.is_finite() {
                    return None;
                }
            }
        }
        return (pending.is_none() && count > 0).then_some(Playlist::Vod(sum));
    }
    for (index, line) in lines.iter().enumerate() {
        if line.starts_with("#EXT-X-STREAM-INF:") {
            let next = lines[index + 1..].iter().find(|line| !line.is_empty())?;
            // A variant URI is the following line, not an arbitrary media tag
            // or an I-frame playlist that omits the feature's actual duration.
            if next.starts_with('#') {
                return None;
            }
            return Some(Playlist::Master((*next).to_string()));
        }
    }
    None
}

async fn probe_url(url: &str) -> Option<f64> {
    let http = client()?;
    let mut target = Url::parse(url).ok()?;
    for depth in 0..=2 {
        let response = read_range(http, &target, 0, RESPONSE_LIMIT as u64 - 1).await?;
        let looks_hls = response
            .bytes
            .iter()
            .copied()
            .find(|byte| !byte.is_ascii_whitespace())
            .is_some_and(|byte| byte == b'#')
            || response.bytes.starts_with(&[0xef, 0xbb, 0xbf]);
        if looks_hls {
            if !response.entire_resource() {
                return None;
            }
            match playlist(&response.bytes)? {
                Playlist::Vod(duration) => return Some(duration),
                Playlist::Master(uri) if depth < 2 => {
                    target = response.url.join(&uri).ok()?;
                }
                _ => return None,
            }
        } else {
            // A master must resolve to a playlist, never silently to an MP4 or
            // a first segment that has no complete-feature duration evidence.
            if depth != 0 {
                return None;
            }
            return mp4_duration(http, response).await;
        }
    }
    None
}

#[derive(Debug)]
struct BoxHeader {
    kind: [u8; 4],
    header_size: usize,
    end: u64,
}

fn box_header(bytes: &[u8], offset: u64, parent_end: u64) -> Option<BoxHeader> {
    let basic = bytes.get(..8)?;
    let size = u32::from_be_bytes(basic[..4].try_into().ok()?);
    let kind = basic[4..8].try_into().ok()?;
    let (size, header_size) = match size {
        0 => (parent_end.checked_sub(offset)?, 8),
        1 => (u64::from_be_bytes(bytes.get(8..16)?.try_into().ok()?), 16),
        value => (value as u64, 8),
    };
    if size < header_size as u64 {
        return None;
    }
    let end = offset.checked_add(size)?;
    (end <= parent_end).then_some(BoxHeader {
        kind,
        header_size,
        end,
    })
}

fn mvhd_duration(payload: &[u8]) -> Option<f64> {
    let (scale_offset, duration_offset, duration_size) = match payload.first()? {
        0 => (12, 16, 4),
        1 => (20, 24, 8),
        _ => return None,
    };
    let timescale = u32::from_be_bytes(
        payload
            .get(scale_offset..scale_offset + 4)?
            .try_into()
            .ok()?,
    );
    if timescale == 0 {
        return None;
    }
    let duration = if duration_size == 4 {
        let value = u32::from_be_bytes(
            payload
                .get(duration_offset..duration_offset + 4)?
                .try_into()
                .ok()?,
        );
        if value == u32::MAX {
            return None;
        } // ISO BMFF's unknown-duration sentinel.
        value as u64
    } else {
        let value = u64::from_be_bytes(
            payload
                .get(duration_offset..duration_offset + 8)?
                .try_into()
                .ok()?,
        );
        if value == u64::MAX {
            return None;
        }
        value
    };
    let seconds = duration as f64 / timescale as f64;
    (seconds.is_finite() && seconds > 0.0).then_some(seconds)
}

async fn mp4_duration(http: &Client, initial: Read) -> Option<f64> {
    // Require valid ranges for MP4. A CDN that ignores Range must not cause a
    // full movie download or turn a small/truncated prefix into metadata proof.
    let total = initial.range?.total;
    let first = box_header(&initial.bytes, 0, total)?;
    if !matches!(&first.kind, b"ftyp" | b"styp" | b"moov") {
        return None;
    }
    let target = initial.url.clone();
    let mut window = initial;
    let mut window_start = 0;
    let mut offset = 0;
    let mut moov_end = None;
    let mut reads = 1;
    for _ in 0..256 {
        let parent_end = moov_end.unwrap_or(total);
        if offset >= parent_end {
            return None;
        }
        let local = offset
            .checked_sub(window_start)
            .and_then(|value| usize::try_from(value).ok());
        let data = local
            .and_then(|index| window.bytes.get(index..))
            .unwrap_or_default();
        let header_length = if data.len() >= 4 && data[..4] == 1u32.to_be_bytes() {
            16
        } else {
            8
        };
        let needed = if data.len() >= header_length && data.get(4..8) == Some(b"mvhd") {
            header_length
                + if data.get(header_length) == Some(&1) {
                    32
                } else {
                    20
                }
        } else {
            header_length
        };
        if data.len() < needed {
            if reads >= MAX_MP4_READS {
                return None;
            }
            let end = offset
                .checked_add(MP4_WINDOW - 1)?
                .min(total.checked_sub(1)?);
            window = read_range(http, &target, offset, end).await?;
            if window.range?.total != total {
                return None;
            }
            window_start = offset;
            reads += 1;
            continue;
        }
        let header = box_header(data, offset, parent_end)?;
        if header.kind == *b"moov" && moov_end.is_none() {
            moov_end = Some(header.end);
            offset = offset.checked_add(header.header_size as u64)?;
        } else if header.kind == *b"mvhd" && moov_end.is_some() {
            let payload_size = usize::try_from(
                header
                    .end
                    .checked_sub(offset)?
                    .checked_sub(header.header_size as u64)?,
            )
            .ok()?;
            let payload = data
                .get(header.header_size..header.header_size.checked_add(payload_size.min(32))?)?;
            return mvhd_duration(payload);
        } else {
            // Only top-level box sizes and moov children guide traversal. In
            // particular, bytes spelling mvhd inside mdat are never inspected.
            offset = header.end;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read as _, Write},
        net::TcpListener,
        thread,
    };

    fn source(url: String) -> StreamSource {
        serde_json::from_value(serde_json::json!({"url":url,"quality":"1080p","language":"Legendado","format":"MP4","is_hls":false})).unwrap()
    }
    struct Fixture {
        path: &'static str,
        status: &'static str,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    }
    fn fixture(path: &'static str, body: &[u8]) -> Fixture {
        Fixture {
            path,
            status: "200 OK",
            headers: vec![],
            body: body.to_vec(),
        }
    }
    fn ranged(path: &'static str, body: &[u8], start: usize, total: usize) -> Fixture {
        Fixture {
            path,
            status: "206 Partial Content",
            headers: vec![(
                "Content-Range".into(),
                format!("bytes {start}-{}/{total}", start + body.len() - 1),
            )],
            body: body.to_vec(),
        }
    }
    fn server(fixtures: Vec<Fixture>) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let task = thread::spawn(move || {
            for fixture in fixtures {
                let deadline = std::time::Instant::now() + Duration::from_secs(8);
                let mut socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            assert!(
                                std::time::Instant::now() < deadline,
                                "probe did not request {}",
                                fixture.path
                            );
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(error) => panic!("fixture listener: {error}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut request = Vec::new();
                while !request.windows(4).any(|part| part == b"\r\n\r\n") {
                    let mut chunk = [0; 1024];
                    let count = socket.read(&mut chunk).unwrap();
                    assert!(count > 0 && request.len() < 16 * 1024);
                    request.extend_from_slice(&chunk[..count]);
                }
                let request = String::from_utf8_lossy(&request);
                assert!(
                    request.starts_with(&format!("GET {} HTTP/1.1", fixture.path)),
                    "unexpected fixture path"
                );
                assert!(request.to_ascii_lowercase().contains("range: bytes="));
                let has_length = fixture
                    .headers
                    .iter()
                    .any(|(key, _)| key.eq_ignore_ascii_case("content-length"));
                let mut response = format!("HTTP/1.1 {}\r\nConnection: close\r\n", fixture.status);
                for (key, value) in fixture.headers {
                    response.push_str(&format!("{key}: {value}\r\n"));
                }
                if !has_length {
                    response.push_str(&format!("Content-Length: {}\r\n", fixture.body.len()));
                }
                response.push_str("\r\n");
                let _ = socket.write_all(response.as_bytes());
                let _ = socket.write_all(&fixture.body);
            }
        });
        (base, task)
    }
    fn run(fixtures: Vec<Fixture>, path: &str) -> Option<f64> {
        let (base, server) = server(fixtures);
        let result = tauri::async_runtime::block_on(probe(&source(format!("{base}{path}"))));
        server.join().unwrap();
        result
    }
    fn atom(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut bytes = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        bytes.extend_from_slice(kind);
        bytes.extend_from_slice(payload);
        bytes
    }
    fn movie(version: u8, seconds: u64) -> Vec<u8> {
        let mut payload = vec![version, 0, 0, 0];
        if version == 0 {
            payload.extend_from_slice(&[0; 8]);
            payload.extend_from_slice(&1000u32.to_be_bytes());
            payload.extend_from_slice(&((seconds * 1000) as u32).to_be_bytes());
        } else {
            payload.extend_from_slice(&[0; 16]);
            payload.extend_from_slice(&1000u32.to_be_bytes());
            payload.extend_from_slice(&(seconds * 1000).to_be_bytes());
        }
        atom(b"moov", &atom(b"mvhd", &payload))
    }
    #[test]
    fn duration_mismatch_uses_absolute_and_relative_tolerance() {
        assert!(contradicts(155 * 60, 1448.03));
        assert!(!contradicts(155 * 60, 9283.0));
        assert!(!contradicts(1000, 1250.0));
        assert!(contradicts(1000, 1250.01));
        assert!(!contradicts(60, 180.0));
        assert!(contradicts(60, 180.01));
        for actual in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(!contradicts(9300, actual));
        }
        assert!(!contradicts(0, 1448.0));
    }
    #[test]
    fn vod_requires_endlist_valid_segments_and_finite_durations() {
        assert_eq!(
            playlist(b"#EXTM3U\n#EXTINF:6.5,\na.ts\n#EXTINF:3.25,\nb.ts\n#EXT-X-ENDLIST\n"),
            Some(Playlist::Vod(9.75))
        );
        for text in [
            "#EXTM3U\n#EXTINF:6,\na.ts\n",
            "#EXTM3U\n#EXTINF:6,\n#EXT-X-ENDLIST\n",
            "#EXTM3U\n#EXTINF:NaN,\na.ts\n#EXT-X-ENDLIST\n",
            "#EXTM3U\n#EXTINF:6,\n#EXTINF:7,\na.ts\n#EXT-X-ENDLIST\n",
            "#EXTM3U\n#EXTINF:6,\na.ts\nb.ts\n#EXT-X-ENDLIST\n",
        ] {
            assert_eq!(playlist(text.as_bytes()), None, "{text}");
        }
    }
    #[test]
    fn hls_master_resolves_relative_variant_without_fetching_media_segments() {
        assert_eq!(run(vec![fixture("/master.m3u8",b"#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=100\nlevels/video.m3u8\n"),fixture("/levels/video.m3u8",b"#EXTM3U\n#EXTINF:9000,\nsegment.ts\n#EXTINF:300,\nother.ts\n#EXT-X-ENDLIST\n")],"/master.m3u8"),Some(9300.0));
    }
    #[test]
    fn hls_nested_master_is_bounded_to_two_followups() {
        assert_eq!(
            run(
                vec![
                    fixture("/a", b"#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nb\n"),
                    fixture("/b", b"#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nc\n"),
                    fixture("/c", b"#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nd\n")
                ],
                "/a"
            ),
            None
        );
    }
    #[test]
    fn hls_live_truncated_and_partial_prefix_are_unknown() {
        assert_eq!(
            run(
                vec![fixture("/live", b"#EXTM3U\n#EXTINF:6,\na.ts\n")],
                "/live"
            ),
            None
        );
        let mut truncated = fixture("/truncated", b"#EXTM3U\n#EXTINF:6,\na.ts\n#EXT-X-ENDLIST\n");
        truncated
            .headers
            .push(("Content-Length".into(), "200".into()));
        assert_eq!(run(vec![truncated], "/truncated"), None);
        let body = b"#EXTM3U\n#EXTINF:6,\na.ts\n#EXT-X-ENDLIST\n";
        assert_eq!(
            run(
                vec![ranged("/partial", body, 0, body.len() + 1)],
                "/partial"
            ),
            None
        );
    }
    #[test]
    fn mp4_mvhd_versions_have_real_timescale_and_reject_sentinels() {
        for version in [0, 1] {
            let bytes = movie(version, 9300);
            assert_eq!(mvhd_duration(&bytes[16..]), Some(9300.0));
        }
        let mut bytes = movie(0, 9300);
        bytes[28..32].fill(0);
        assert_eq!(mvhd_duration(&bytes[16..]), None);
        let mut payload = vec![0; 32];
        payload[12..16].copy_from_slice(&1000u32.to_be_bytes());
        payload[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(mvhd_duration(&payload), None);
        assert_eq!(mvhd_duration(&[1, 0, 0, 0]), None);
    }
    #[test]
    fn mp4_fast_start_reads_mvhd_without_a_movie_download() {
        for version in [0, 1] {
            let mut bytes = atom(b"ftyp", b"isom0000");
            bytes.extend(movie(version, 9300));
            assert_eq!(
                run(vec![ranged("/movie", &bytes, 0, bytes.len())], "/movie"),
                Some(9300.0)
            );
        }
    }
    #[test]
    fn mp4_seeks_past_mdat_by_box_size_to_tail_moov() {
        let mut bytes = atom(b"ftyp", b"isom0000");
        bytes.extend(atom(b"mdat", &vec![0; RESPONSE_LIMIT + 16]));
        let moov_start = bytes.len();
        bytes.extend(movie(1, 9300));
        assert_eq!(
            run(
                vec![
                    ranged("/tail", &bytes[..RESPONSE_LIMIT], 0, bytes.len()),
                    ranged("/tail", &bytes[moov_start..], moov_start, bytes.len())
                ],
                "/tail"
            ),
            Some(9300.0)
        );
    }
    #[test]
    fn mp4_ignored_ranges_and_mvhd_text_inside_mdat_are_unknown() {
        let mut bytes = atom(b"ftyp", b"isom0000");
        bytes.extend(movie(0, 9300));
        assert_eq!(run(vec![fixture("/no-range", &bytes)], "/no-range"), None);
        let mut bytes = atom(b"ftyp", b"isom0000");
        bytes.extend(atom(b"mdat", &movie(0, 9300)));
        bytes.extend(atom(b"free", b"nothing"));
        assert_eq!(
            run(vec![ranged("/fake", &bytes, 0, bytes.len())], "/fake"),
            None
        );
        let mut wrong = ranged("/bad-range", &bytes, 1, bytes.len() + 1);
        wrong
            .headers
            .push(("Content-Type".into(), "video/mp4".into()));
        assert_eq!(run(vec![wrong], "/bad-range"), None);
    }
    #[test]
    fn malicious_box_sizes_cannot_escape_the_parent() {
        assert!(box_header(&[0, 0, 0, 4, b'm', b'o', b'o', b'v'], 0, 8).is_none());
        assert!(box_header(&[0, 0, 0, 16, b'm', b'o', b'o', b'v'], 0, 8).is_none());
        let mut overflow = vec![0, 0, 0, 1, b'm', b'o', b'o', b'v'];
        overflow.extend_from_slice(&u64::MAX.to_be_bytes());
        assert!(box_header(&overflow, 8, u64::MAX).is_none());
    }
    #[test]
    fn relative_variants_use_the_redirected_playlist_directory() {
        let mut redirect = fixture("/start", b"");
        redirect.status = "302 Found";
        redirect
            .headers
            .push(("Location".into(), "/nested/master.m3u8".into()));
        assert_eq!(
            run(
                vec![
                    redirect,
                    fixture(
                        "/nested/master.m3u8",
                        b"#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nvariant.m3u8\n"
                    ),
                    fixture(
                        "/nested/variant.m3u8",
                        b"#EXTM3U\n#EXTINF:9300,\na.ts\n#EXT-X-ENDLIST\n"
                    )
                ],
                "/start"
            ),
            Some(9300.0)
        );
    }
    #[test]
    fn oversized_playlist_and_ignored_tail_range_are_unknown() {
        let mut oversized = b"#EXTM3U\n".to_vec();
        oversized.resize(RESPONSE_LIMIT + 1, b' ');
        assert_eq!(
            run(vec![fixture("/oversized", &oversized)], "/oversized"),
            None
        );
        let mut bytes = atom(b"ftyp", b"isom0000");
        bytes.extend(atom(b"mdat", &vec![0; RESPONSE_LIMIT + 16]));
        let moov_start = bytes.len();
        bytes.extend(movie(0, 9300));
        assert_eq!(
            run(
                vec![
                    ranged("/ignored-tail", &bytes[..RESPONSE_LIMIT], 0, bytes.len()),
                    fixture("/ignored-tail", &bytes[moov_start..])
                ],
                "/ignored-tail"
            ),
            None
        );
    }
}
