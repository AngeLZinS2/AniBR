use std::{
    collections::HashMap,
    future::Future,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};
use tokio::{sync::watch, task::JoinSet};

pub const CANCELLED: &str = "Reprodução cancelada";

/// Shared between discovery and torrent preparation for one playback session.
/// Watch preserves cancellation even when it arrives before a waiter subscribes.
#[derive(Clone)]
pub struct PlaybackRequest {
    state: Arc<watch::Sender<bool>>,
}
impl PlaybackRequest {
    fn new() -> Self {
        let (sender, _) = watch::channel(false);
        Self { state: Arc::new(sender) }
    }
    pub fn cancel(&self) { self.state.send_replace(true); }
    pub fn check(&self) -> Result<(), String> {
        if *self.state.borrow() { Err(CANCELLED.into()) } else { Ok(()) }
    }
    async fn cancelled(&self) {
        let mut receiver = self.state.subscribe();
        while !*receiver.borrow_and_update() {
            if receiver.changed().await.is_err() { return; }
        }
    }
    pub async fn run<F: Future>(&self, operation: F) -> Result<F::Output, String> {
        tokio::select! {
            biased;
            _ = self.cancelled() => Err(CANCELLED.into()),
            result = operation => { self.check()?; Ok(result) }
        }
    }
}

type Requests = HashMap<String, (Instant, PlaybackRequest)>;
fn registry() -> &'static Mutex<Requests> {
    static REQUESTS: OnceLock<Mutex<Requests>> = OnceLock::new();
    REQUESTS.get_or_init(|| Mutex::new(HashMap::new()))
}
pub fn request(id: Option<&str>) -> Result<PlaybackRequest, String> {
    let Some(id) = id else { return Ok(PlaybackRequest::new()); };
    if id.is_empty() || id.len() > 128 { return Err("Identificação de reprodução inválida".into()); }
    let mut requests = registry().lock().map_err(|_| "Sessão de reprodução indisponível")?;
    // Keep cancellation tombstones to cover cancel-before-invoke races. Never
    // evict a token still held by an operation, even on a long-running session.
    requests.retain(|_, (seen, token)| seen.elapsed() < Duration::from_secs(1800) || Arc::strong_count(&token.state) > 1);
    let (seen, token) = requests.entry(id.into()).or_insert_with(|| (Instant::now(), PlaybackRequest::new()));
    *seen = Instant::now();
    Ok(token.clone())
}
#[tauri::command]
pub fn cancel_playback_request(request_id: String) -> Result<(), String> {
    request(Some(&request_id))?.cancel();
    Ok(())
}

/// A rolling queue: completed jobs immediately release a slot. JoinSet aborts
/// pending provider futures on cancellation/drop instead of detaching them.
pub async fn run_bounded<I, O, F, Fut, Update>(
    items: Vec<I>, limit: usize, request: &PlaybackRequest, run: F, mut update: Update,
) -> Result<(), String>
where
    I: Send + 'static,
    O: Send + 'static,
    F: Fn(I) -> Fut,
    Fut: Future<Output = O> + Send + 'static,
    Update: FnMut(O, usize, usize),
{
    request.check()?;
    let total = items.len();
    let mut remaining = items.into_iter();
    let mut tasks = JoinSet::new();
    for item in remaining.by_ref().take(limit.max(1)) { tasks.spawn(run(item)); }
    let mut completed = 0;
    while let Some(result) = request.run(tasks.join_next()).await? {
        let output = result.map_err(|_| "Não foi possível concluir uma consulta de fontes")?;
        request.check()?;
        completed += 1;
        update(output, completed, total);
        request.check()?;
        if let Some(item) = remaining.next() { tasks.spawn(run(item)); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::{mpsc, oneshot};

    #[test]
    fn cancel_before_start_is_remembered_and_sessions_are_independent() {
        let id = uuid::Uuid::new_v4().to_string();
        cancel_playback_request(id.clone()).unwrap();
        assert_eq!(request(Some(&id)).unwrap().check().unwrap_err(), CANCELLED);
        assert!(request(Some(&uuid::Uuid::new_v4().to_string())).unwrap().check().is_ok());
    }
    #[test]
    fn queue_reports_fast_results_and_refills_before_slow_job_finishes() {
        tauri::async_runtime::block_on(async {
            let request = request(None).unwrap();
            let (events, mut received) = mpsc::unbounded_channel();
            let mut releases = Vec::new();
            let mut items = Vec::new();
            for index in 0..3 {
                let (send, receive) = oneshot::channel();
                releases.push(Some(send));
                items.push((index, receive));
            }
            let progress = events.clone();
            let queue = tokio::spawn(async move {
                run_bounded(items, 2, &request, move |(index, release)| {
                    let events = events.clone();
                    async move {
                        events.send(("started", index)).unwrap();
                        release.await.unwrap();
                        index
                    }
                }, move |index, completed, total| {
                    assert_eq!(total, 3);
                    progress.send(("completed", index)).unwrap();
                    if completed == 3 { progress.send(("finished", total)).unwrap(); }
                }).await.unwrap();
            });
            let mut started = vec![received.recv().await.unwrap(), received.recv().await.unwrap()];
            started.sort();
            assert_eq!(started, vec![("started", 0), ("started", 1)]);
            assert!(received.try_recv().is_err(), "third job must obey concurrency limit");
            releases[1].take().unwrap().send(()).unwrap();
            assert_eq!(received.recv().await.unwrap(), ("completed", 1));
            assert_eq!(received.recv().await.unwrap(), ("started", 2));
            releases[2].take().unwrap().send(()).unwrap();
            assert_eq!(received.recv().await.unwrap(), ("completed", 2));
            releases[0].take().unwrap().send(()).unwrap();
            assert_eq!(received.recv().await.unwrap(), ("completed", 0));
            assert_eq!(received.recv().await.unwrap(), ("finished", 3));
            queue.await.unwrap();
        });
    }
    #[test]
    fn cancellation_drops_active_work_without_starting_queued_jobs() {
        struct DropSignal(mpsc::UnboundedSender<&'static str>);
        impl Drop for DropSignal { fn drop(&mut self) { let _ = self.0.send("dropped"); } }
        tauri::async_runtime::block_on(async {
            let token = request(None).unwrap();
            let cancel = token.clone();
            let (events, mut received) = mpsc::unbounded_channel();
            let queue = tokio::spawn(async move {
                run_bounded(vec![0, 1], 1, &token, move |_| {
                    let events = events.clone();
                    async move {
                        let _guard = DropSignal(events.clone());
                        events.send("started").unwrap();
                        std::future::pending::<()>().await;
                    }
                }, |_, _, _| panic!("cancelled work must not publish progress")).await
            });
            assert_eq!(received.recv().await.unwrap(), "started");
            cancel.cancel();
            let outcome = tokio::time::timeout(Duration::from_secs(2), queue).await.unwrap().unwrap();
            assert_eq!(outcome.unwrap_err(), CANCELLED);
            assert_eq!(tokio::time::timeout(Duration::from_secs(2), received.recv()).await.unwrap(), Some("dropped"));
            assert!(received.recv().await.is_none(), "queued job must never start");
        });
    }
}
