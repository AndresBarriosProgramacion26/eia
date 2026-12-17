use clap::Parser;
use eza::config::{Cli, PolicyChoice};
use eza::engine::{EvictionPolicy, GdsfPolicy, LruPolicy};
use eza::lease::LeaseCoordinator;
use eza::server::{DynState, run};
use eza::state::ServerState;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
    let cli = Cli::parse();
    if cli.max_entries == 0 {
        return Err("--max-entries must be at least 1".into());
    }
    let (policy, name): (Box<dyn EvictionPolicy + Send>, &str) = match cli.eviction_policy {
        PolicyChoice::Gdsf => (Box::new(GdsfPolicy::new()), "GDSF"),
        PolicyChoice::Lru => (Box::new(LruPolicy::new()), "LRU"),
    };
    let state: DynState = Arc::new(Mutex::new(ServerState::new(
        cli.state_config(),
        policy,
        LeaseCoordinator::new()?,
    )));
    let listener = TcpListener::bind((cli.host.as_str(), cli.port)).await?;
    let metrics_listener = TcpListener::bind((cli.host.as_str(), cli.metrics_port)).await?;
    tracing::info!(address = %listener.local_addr()?, "EZÃ listening");
    tracing::info!(address = %metrics_listener.local_addr()?, "EZÃ metrics listening");
    tokio::try_join!(
        run(listener, Arc::clone(&state), name.to_owned()),
        eza::metrics::run(metrics_listener, state)
    )?;
    Ok(())
}
