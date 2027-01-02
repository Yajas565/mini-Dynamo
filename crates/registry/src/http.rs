use std::sync::atomic::Ordering;

use axum::{
    Router,
    extract::{State, Path, Json},
    routing::{get, post, delete},
    http::StatusCode,
};
use common::discovery::{RegisterRequest, RegisterResponse, WorkerView};
use serde_json::{Value, json};
use crate::registry::{Registry, RegistryError};


pub fn create_router(registry: Registry) -> Router {

    Router::new()
        .route("/register", post(register))
        .route("/heartbeat/{id}", post(heartbeat))
        .route("/workers", get(list_workers))
        .route("/worker/{id}", delete(remove_worker))
        .route("/health", get(health))
        .route("/ready", get(ready))
        .with_state(registry)
}

// Post /register
async fn register(
    State(registry): State<Registry>,
    Json(req): Json<RegisterRequest>
) -> Json<RegisterResponse> {
    
    let response = registry.register(req);

    Json(response)
}

// Post /heartbeat/{id}
async fn heartbeat(
    State(registry): State<Registry>,
    Path(id): Path<u64>,
) -> StatusCode {

    match registry.heartbeat(id){
        Ok(_) => StatusCode::OK,
        Err(RegistryError::UnknownWorker) => StatusCode::NOT_FOUND,
    }
}

// Get /workers
async fn list_workers(
    State(registry): State<Registry>,
) -> Json<Vec<WorkerView>> {

    Json(registry.list())
}

// Delete /worker/{id}
async fn remove_worker(
    State(registry): State<Registry>,
    Path(id): Path<u64>,
) -> StatusCode {
    if registry.remove(id) {
        return StatusCode::NO_CONTENT;
    }

    StatusCode::NOT_FOUND
}

async fn health() -> (StatusCode, Json<Value>) {

    (StatusCode::OK, Json(json!({"status" : "ok"})))
}

async fn ready(
    State(state): State<Registry>,
) -> StatusCode {

    let ready_flag = state.ready.load(Ordering::Relaxed);

    if ready_flag {

        return StatusCode::OK;
    }

    return StatusCode::SERVICE_UNAVAILABLE;
}
