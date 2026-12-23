use common::discovery::RegisterRequest;
use crate::registry::{Registry, RegistryError};
use tokio::time::{Duration, self, Instant};
// these tests are there to verify registrys state management logic

pub fn create_request(port: u16) -> RegisterRequest {

    RegisterRequest {
        address: format!("127.0.0.1:{}", port),
        model: "fake-1".to_string(),
    }
}

#[tokio::test(start_paused = true)]
async fn registsering_two_workers() {
    let registry = Registry::new(Duration::from_secs(6));

    let response1 = registry.register(create_request(4000));
    let response2 = registry.register(create_request(4001));

    assert_eq!(registry.list().len(), 2);
    assert_ne!(response1.worker_id, response2.worker_id);
}

#[tokio::test(start_paused = true)]
async fn sending_heartbeats_to_registry() {
    
    let registry = Registry::new(Duration::from_secs(6));

    let response = registry.register(create_request(4000));

    time::advance(Duration::from_secs(3)).await;

    registry.heartbeat(response.worker_id).unwrap();

    time::advance(Duration::from_secs(3)).await;

    let removed = registry.reap(Instant::now());

    assert!(removed.is_empty());
    assert_eq!(registry.list().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn removes_expired_workers() {
    let registry = Registry::new(Duration::from_secs(6));

    let response = registry.register(create_request(4000));

    time::advance(Duration::from_secs(7)).await;

    let removed = registry.reap(Instant::now());

    assert!(removed.len() == 1);
    assert_eq!(registry.list().len(), 0);
}

#[tokio::test(start_paused = true)]
async fn unknown_worker_heartbeat_request_fails() {
    let registry = Registry::new(Duration::from_secs(6));

    let result = registry.heartbeat(999);

    assert!(matches!(result, Err(RegistryError::UnknownWorker)));
}

