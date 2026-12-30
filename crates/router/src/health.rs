use std::{collections::HashMap, sync::{Arc, RwLock}, time::{Duration, Instant}};


#[derive(Clone)]
pub struct WorkerHealth {
    failures: Arc<RwLock<HashMap<u64, Instant>>>,
    cooldown: Duration,
}

impl Default for WorkerHealth{

    fn default() -> Self {

        Self::new(Duration::from_secs(5))
    }
}

impl WorkerHealth {

    pub fn new(cooldown: Duration) -> Self {
        Self {
            failures: Arc::new(RwLock::new(HashMap::new())),
            cooldown: cooldown,
        }
    }

    pub fn mark_failed(&self, worker_id: u64) {

        let mut failures = self.failures.write().unwrap();

        failures
        .insert(worker_id, Instant::now());
    }

    pub fn is_available(&self, worker_id: u64) -> bool {

        let mut failures = self.failures.write().unwrap();

        match failures.get(&worker_id)
        {
            Some(result) if result.elapsed() < self.cooldown => false,

            Some(_) => {
                failures
                .remove(&worker_id);
                
                true
            }

            None => true
        }
    }
}

