mod line_splitter;
mod discovery;
mod attempt;
use core::time;
use std::net::SocketAddr;
use std::sync::Arc;
use async_stream::stream;
use futures::StreamExt;
use router::{health::WorkerHealth, load::LoadTracker, policy::{LeastLoaded, RoundRobin, RoutingPolicy}};
use crate::discovery::spawn_discovery;
use reqwest::Client;
use frontend::{AppState, build_app};


struct Config {
    policy: String,
}

impl Config {

    fn from_args() -> Self {
        
        let args: Vec<String> = std::env::args().collect();

        let policy = args
            .get(1)
            .cloned()
            .unwrap_or_else(|| "rr".to_string());

        Self {
            policy: policy,
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();

    let registry_url = "http://127.0.0.1:3001".to_string();

    let client = Client::builder()
        .connect_timeout(time::Duration::from_secs(1))
        .build()?;

    let workers = spawn_discovery(client.clone(), registry_url).await;

    let load_tracker = LoadTracker::default();

    let policy: Arc<dyn RoutingPolicy> = match Config::from_args().policy.as_str() {
        "rr" => Arc::new(RoundRobin::new()),
        "least" => Arc::new(LeastLoaded::new()),
        other => panic!("unknown routing policy: {other}, use rr or least"),
    };

    let state = AppState {
        load: load_tracker,
        health: WorkerHealth::default(),
        policy: policy,
        workers: workers,
        client: client,
    };

    let app = build_app(state);

    let address = SocketAddr::from(([127,0,0,1], 3000));

    let listener = tokio::net::TcpListener::bind(address)
        .await?;

    tracing::info!("Frontend server listening on port 3000");

    axum::serve(listener, app)
    .await?;

    Ok(())
}