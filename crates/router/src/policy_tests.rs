use common::discovery::WorkerView;
use crate::policy::{LeastLoaded, RoundRobin, RoutingPolicy};
use crate::load::LoadTracker;


fn workers() -> Vec<WorkerView> {

    vec![
        WorkerView {
            address: "127.0.0.1:3000".to_string(),
            worker_id: 0, 
            model: "fake".to_string(),
        },
        WorkerView {
            address: "127.0.0.1:3001".to_string(),
            worker_id: 1, 
            model: "fake".to_string(),
        },
        WorkerView {
            address: "127.0.0.1:3002".to_string(),
            worker_id: 2, 
            model: "fake".to_string(),
        },
    ]
}

#[test]
pub fn round_robin_cycles_through_workers() {

    let workers = workers();
    let policy = RoundRobin::new();
    let load = LoadTracker::default();

    let req_pattern: Vec<u64> = (0..6)
        .map(|_| policy.pick(&workers, &load).unwrap().worker_id)
        .collect();

    assert_eq!(req_pattern, vec![0, 1, 2, 0, 1, 2]);
}

#[test]
pub fn least_loaded_selects_worker_with_least_load() {
    
    let workers = workers();
    let policy = LeastLoaded::new();
    let load = LoadTracker::default();

    let _guard1 = load.acquire(1);
    let _guard2 = load.acquire(1);
    let _guard3 = load.acquire(2);

    let selected_id = policy.pick(&workers, &load).unwrap().worker_id;

    assert_eq!(selected_id, 0);
}


#[test]
pub fn both_policies_return_none_for_empty_workers() {

    let round_robin = RoundRobin::new();
    let least_loaded = LeastLoaded::new();

    let workers = [];
    let load = LoadTracker::default();

    assert!(round_robin.pick(&workers, &load).is_none());
    assert!(least_loaded.pick(&workers, &load).is_none());
}