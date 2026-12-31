pub mod proxy;
pub mod line_splitter;
pub mod discovery;
pub mod attempt;

use std::sync::Arc;

use axum::{Router, routing::post};
use common::discovery::WorkerView;
use reqwest::Client;
use router::{health::WorkerHealth, load::LoadTracker, policy::RoutingPolicy};
use tokio::sync::watch;
use proxy::generate;




#[derive(Clone)]
pub struct AppState {
    pub load: LoadTracker,
    pub health: WorkerHealth,
    pub policy: Arc<dyn RoutingPolicy>,
    pub workers: watch::Receiver<Vec<WorkerView>>,
    pub client: Client,
}


pub fn build_app(state: AppState) -> Router {

    Router::new()
    .route("/generate", post(generate)
    .with_state(state)
    )
}