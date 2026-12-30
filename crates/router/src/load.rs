use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use std::sync::RwLock;

#[derive(Default, Clone)]
pub struct LoadTracker {
    inner: Arc<RwLock<HashMap<u64, Arc<AtomicUsize>>>>,
}

impl LoadTracker {

    pub fn load(&self, worker_id: u64) -> usize {
        
        let mut workers = self.inner
            .read()
            .unwrap();

        workers 
            .get(&worker_id)
            .map(|counter| counter.load(Ordering::Relaxed))
            .unwrap_or(0)
    }


    pub fn acquire(&self, worker_id: u64) -> InflightGuard {

        let counter = {

            let mut workers = self.inner
                .write()
                .unwrap();

            workers
                .entry(worker_id)
                .or_insert_with(|| Arc::new(AtomicUsize::new(0)))
                .clone()
        };

        counter.fetch_add(1, Ordering::Relaxed);

        InflightGuard {
            counter: counter,
        }

    }
}

pub struct InflightGuard {
    counter: Arc<AtomicUsize>,
}

// whenever the request either goes out of scope, fails etc etc, then it will be dropped automatically because of Drop trait.
// RAII(resource acquisition is initialization)
impl Drop for InflightGuard {

    fn drop(&mut self) {

        self.counter.fetch_sub(1, Ordering::Relaxed);
    }
}


#[cfg(test)]
#[path = "load_tests.rs"]
mod tests;