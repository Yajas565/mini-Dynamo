mod registry;
mod http;
use std::sync::atomic::Ordering;

use tokio::time::{Instant, Duration, self};
use registry::Registry;

use crate::http::create_router;


#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let registry = Registry::new(Duration::from_secs(6));

    // starting the background reaper task
    let reaper = registry.clone();

    tokio::spawn(async move {

        let mut tick = time::interval(Duration::from_secs(1));

        loop {
            tick.tick().await;

            let expired_ids = reaper.reap(Instant::now());

            for id in expired_ids {
                tracing::warn!(worker_id = id, "lease expired, removed");
            }
        }
    });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.expect("failed to bind port 3001");

    tracing::info!("Registry listerning on port 3001");

    //marking the registry ready.
    registry.ready.store(true, Ordering::Relaxed);

    let app = create_router(registry.clone());

    axum::serve(listener, app)
        .await
        .expect("Registry server failed");

}