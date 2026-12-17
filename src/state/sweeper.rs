use super::ServerState;
use crate::engine::EvictionPolicy;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Background cleanup. Dropping the handle stops and joins the worker.
pub struct SweepWorker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for SweepWorker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            handle.thread().unpark();
            let _ = handle.join();
        }
    }
}

pub fn start_sweeper<P: EvictionPolicy + Send + 'static>(
    state: &Arc<Mutex<ServerState<P>>>,
    interval: Duration,
) -> SweepWorker {
    assert!(!interval.is_zero(), "sweep interval must be positive");
    let weak: Weak<Mutex<ServerState<P>>> = Arc::downgrade(state);
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        loop {
            thread::park_timeout(interval);
            if stopping.load(Ordering::Acquire) {
                break;
            }
            let Some(state) = weak.upgrade() else { break };
            let mut guard = state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.sweep_expired(Instant::now());
        }
    });
    SweepWorker {
        stop,
        handle: Some(handle),
    }
}
