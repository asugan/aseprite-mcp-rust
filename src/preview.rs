use super::*;
use std::{
    fs::File,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use tiny_http::{Header, Response, Server as Http};

pub struct Preview {
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Drop for Preview {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
fn lookup(root: &Path, url: &str) -> Option<(File, &'static str)> {
    let rel = url.split('?').next()?.trim_start_matches('/');
    let rel = if rel.is_empty() { "index.html" } else { rel };
    let file = root.join(rel).canonicalize().ok()?;
    if !file.starts_with(root) || !file.is_file() {
        return None;
    }
    let mime = match file.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "html" => "text/html",
        "png" => "image/png",
        "gif" => "image/gif",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "css" => "text/css",
        "js" => "text/javascript",
        "json" => "application/json",
        _ => "application/octet-stream",
    };
    Some((File::open(file).ok()?, mime))
}
pub fn run(session: &Session, n: &str, a: &V) -> Result<String> {
    let port = u16::try_from(a.i("port"))?;
    ensure!(port != 0, "Invalid port");
    let mut servers = session.previews.lock().unwrap();
    if n == "stop_preview_server" {
        servers
            .remove(&port)
            .context("No preview server running on this port")?;
        return Ok(format!("Stopped preview server on port {port}"));
    }
    ensure!(
        !servers.contains_key(&port),
        "Preview server already running"
    );
    let dir = a.s("directory");
    core::check_path(dir)?;
    let root = Path::new(dir).canonicalize()?;
    ensure!(root.is_dir(), "Directory not found");
    let http = Http::http(("127.0.0.1", port)).map_err(|e| anyhow::anyhow!("{e}"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let signal = stop.clone();
    let worker = thread::spawn(move || {
        while !signal.load(Ordering::Acquire) {
            match http.recv_timeout(Duration::from_millis(50)) {
                Ok(Some(req)) => {
                    if let Some((file, mime)) = lookup(&root, req.url()) {
                        let _ = req.respond(
                            Response::from_file(file)
                                .with_header(Header::from_bytes("Content-Type", mime).unwrap()),
                        );
                    } else {
                        let _ = req.respond(Response::empty(404));
                    }
                }
                Ok(None) => (),
                Err(_) => break,
            }
        }
    });
    servers.insert(
        port,
        Preview {
            stop,
            worker: Some(worker),
        },
    );
    Ok(format!(
        "Preview server running at http://127.0.0.1:{port}/"
    ))
}
