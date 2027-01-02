use common::discovery::{RegisterRequest, RegisterResponse, WorkerView};
use std::{
    collections::HashMap, sync::{Arc, RwLock, atomic::{AtomicBool, AtomicU64, Ordering}},
};
use tokio::time::{Instant, Duration};


struct WorkerRecord {
    info: WorkerView,
    last_seen: Instant,
}

#[derive(Clone)]
pub struct Registry {
    inner: Arc<RwLock<HashMap<u64, WorkerRecord>>>,
    next_id: Arc<AtomicU64>,
    ttl: Duration,
    pub ready: Arc<AtomicBool>,
}

#[derive(Debug)]
pub enum RegistryError {
    UnknownWorker,
}


impl Registry {
    pub fn new(ttl: Duration) -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(AtomicU64::new(1)),
            ttl: ttl,
            ready: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn register(&self, request : RegisterRequest) -> RegisterResponse {
        let worker_id = self.next_id.fetch_add(1, Ordering::Relaxed);

        let worker_record = WorkerRecord {
            info: WorkerView {
                worker_id: worker_id,
                address: request.address,
                model: request.model
            },
            last_seen: Instant::now(),
        };

        self.inner
            .write()
            .expect("registry lock poisoned")
            .insert(worker_id, worker_record);

        tracing::info!("Worker registered: worker id = {}", worker_id);

        RegisterResponse {
            worker_id: worker_id,
            ttl_secs: self.ttl.as_secs(),
        }
    }

    pub fn heartbeat(&self, id: u64) -> Result<(), RegistryError>{
        let mut workers = self.inner.write().expect("registry lock poisoned");

        match workers.get_mut(&id) {
            Some(worker) => {
                worker.last_seen = Instant::now();
                Ok(())
            }
            None => Err(RegistryError::UnknownWorker),
        }
    }

    pub fn list(&self) -> Vec<WorkerView> {
        let workers = self.inner.read().expect("registry lock poisoned");
        
        workers
            .values()
            .map(|worker| worker.info.clone())
            .collect()
    }

    pub fn reap(&self, now: Instant) -> Vec<u64>{

        let mut workers = self.inner.write().expect("registry lock poisoned");

        let mut removed_ids = Vec::new();

        workers.retain(
            |id, worker| {

                let expired = now.saturating_duration_since(worker.last_seen)  >= self.ttl;

                if expired {
                    removed_ids.push(*id);
                }

                !expired
            }
        );
        removed_ids
    }

    pub fn remove(&self, id: u64) -> bool {

        tracing::info!("Removing worker id = {}", id);

        self.inner
            .write()
            .expect("registry lock poisoned")
            .remove(&id)
            .is_some()
    }
}


// this tells to the rust, that compile the registry_tests file only when running tests.
#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;