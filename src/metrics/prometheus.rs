use crate::server::DynState;
use std::io;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Duration, timeout};

const MAX_HEADERS: usize = 8192;
const HEADER_TIMEOUT: Duration = Duration::from_secs(2);

/// Snapshot all counters while holding one short mutex guard.
pub fn render(state: &DynState) -> String {
    let guard = state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let stats = guard.stats();
    let values = [
        (
            "eza_production_hits_total",
            "counter",
            stats.production_hits.to_string(),
        ),
        (
            "eza_production_misses_total",
            "counter",
            stats.production_misses.to_string(),
        ),
        (
            "eza_shadow_lru_hits_total",
            "counter",
            stats.shadow_lru_hits.to_string(),
        ),
        (
            "eza_shadow_lru_misses_total",
            "counter",
            stats.shadow_lru_misses.to_string(),
        ),
        (
            "eza_production_cost_micro_usd_total",
            "counter",
            stats.production_cost_micro_usd.to_string(),
        ),
        (
            "eza_shadow_lru_cost_micro_usd_total",
            "counter",
            stats.shadow_lru_cost_micro_usd.to_string(),
        ),
        (
            "eza_eviction_savings_micro_usd",
            "gauge",
            stats.eviction_savings_micro_usd.to_string(),
        ),
        (
            "eza_stampede_avoided_micro_usd_total",
            "counter",
            stats.stampede_avoided_micro_usd.to_string(),
        ),
        (
            "eza_coalesced_waits_total",
            "counter",
            stats.coalesced_waits.to_string(),
        ),
        (
            "eza_evictions_total",
            "counter",
            guard.cache().evictions().to_string(),
        ),
        (
            "eza_expirations_total",
            "counter",
            guard.cache().expirations().to_string(),
        ),
        (
            "eza_entries_current",
            "gauge",
            guard.cache().entry_count().to_string(),
        ),
        (
            "eza_memory_bytes_current",
            "gauge",
            stats.production_bytes.to_string(),
        ),
        (
            "eza_shadow_metadata_bytes_current",
            "gauge",
            stats.shadow_metadata_bytes.to_string(),
        ),
        (
            "eza_active_leases_current",
            "gauge",
            guard.active_lease_count().to_string(),
        ),
    ];
    let mut output = String::new();
    for (name, kind, value) in values {
        output.push_str(&format!("# TYPE {name} {kind}\n{name} {value}\n"));
    }
    output
}

async fn handle(mut stream: TcpStream, state: DynState) -> io::Result<()> {
    let mut request = Vec::with_capacity(1024);
    let read_headers = async {
        loop {
            if request.windows(4).any(|w| w == b"\r\n\r\n") {
                return Ok::<(), io::Error>(());
            }
            if request.len() >= MAX_HEADERS {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "headers too large",
                ));
            }
            let mut chunk = [0u8; 1024];
            let n = stream.read(&mut chunk).await?;
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "incomplete headers",
                ));
            }
            request.extend_from_slice(&chunk[..n]);
            if request.len() > MAX_HEADERS {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "headers too large",
                ));
            }
        }
    };
    let header_result = timeout(HEADER_TIMEOUT, read_headers).await;
    let (status, body, content_type) = match header_result {
        Ok(Ok(())) => {
            let line = request.split(|b| *b == b'\n').next().unwrap_or_default();
            if line == b"GET /metrics HTTP/1.1\r" || line == b"GET /metrics HTTP/1.0\r" {
                ("200 OK", render(&state), "text/plain; version=0.0.4")
            } else {
                ("404 Not Found", "Not Found\n".to_owned(), "text/plain")
            }
        }
        _ => ("400 Bad Request", "Bad Request\n".to_owned(), "text/plain"),
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).await?;
    Ok(())
}

pub async fn run(listener: TcpListener, state: DynState) -> io::Result<()> {
    loop {
        let (socket, _) = listener.accept().await?;
        let state = Arc::clone(&state);
        tokio::spawn(async move {
            if let Err(error) = handle(socket, state).await {
                tracing::debug!(%error,"metrics connection error");
            }
        });
    }
}
