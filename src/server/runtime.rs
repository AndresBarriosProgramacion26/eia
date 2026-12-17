use super::connection::handle_connection;
use crate::engine::EvictionPolicy;
use crate::state::ServerState;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::TcpListener;

pub type DynPolicy = Box<dyn EvictionPolicy + Send>;
pub type DynState = Arc<Mutex<ServerState<DynPolicy>>>;

/// Run TCP clients and periodic expiration cleanup. No lock is held over await.
pub async fn run(listener: TcpListener, state: DynState, policy: String) -> io::Result<()> {
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (socket, _) = accepted?;
                let state = Arc::clone(&state);
                let policy = policy.clone();
                tokio::spawn(async move {
                    if let Err(error) = handle_connection(socket, state, policy).await {
                        tracing::debug!(%error, "connection ended with I/O error");
                    }
                });
            }
            _ = interval.tick() => {
                let mut guard = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                guard.sweep_expired(Instant::now());
            }
        }
    }
}
