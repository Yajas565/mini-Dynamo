use common::discovery::WorkerView;
use crate::load::LoadTracker;
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc};


pub trait RoutingPolicy : Send + Sync {

    //using &self, because what if multiple instances of the same policy like roundrobin are used to forward the requests
    fn pick(
        &self,
        workers: &[WorkerView],
        load: &LoadTracker,
    ) -> Option<WorkerView>;
    // returning option because, it is possible that there are no workers at all.
}


pub struct RoundRobin {
    counter: AtomicUsize,
}

impl RoundRobin {

    pub fn new() -> Self {
        Self {
            counter: AtomicUsize::new(0),
        }
    }
}


impl RoutingPolicy for RoundRobin {

    fn pick(
        &self,
        workers: &[WorkerView],
        _load: &LoadTracker,
    ) -> Option<WorkerView> {

        if workers.is_empty() {
            return None;
        }

        let index = self.counter.fetch_add(1, Ordering::Relaxed) % workers.len();

        Some(workers[index].clone())
    }
}


pub struct LeastLoaded {}

impl LeastLoaded {
    pub fn new() -> Self {
        Self{}
    }
}


impl RoutingPolicy for LeastLoaded {
    
    fn pick(
        &self,
        workers: &[WorkerView],
        load: &LoadTracker,
    ) -> Option<WorkerView> {

        workers
            .iter()
            .min_by_key(|worker| load.load(worker.worker_id))
            .cloned()
    }
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
