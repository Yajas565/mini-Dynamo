mod engine;
use crate::engine::spawn_generate;
use axum::extract::State;
use axum::routing::get;
use common::discovery::{RegisterRequest, RegisterResponse};
use common::worker_protocol::{TokenEvent};
use common::protocol::ChatRequest;
use async_stream::stream;
use axum::{extract::Json, response:: Response, Router, routing::post, body::{Body, self}};
use serde_json::{Value, json};
use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use reqwest::{Client, StatusCode, header};
use tokio::time;

#[derive(Clone)]
struct WorkerState {
    ready: Arc<AtomicBool>,
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let port: u16 = std::env::args()
        .nth(1)
        .unwrap_or("4000".to_string())
        .parse()?;

    let registry_url = "http://127.0.0.1:3001".to_string();

    let address = format!("127.0.0.1:{}", port);

    let worker_state = WorkerState { ready: Arc::new(AtomicBool::new(false)) };

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port))
        .await?;
    
    let app = create_router(worker_state.clone()).await;

    tracing::info!("server listening on port: {}", port);

    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("Worker HTTP server failed");
    });

    let client = Client::new();

    tracing::info!("registering the worker");

    let mut registration = register_worker(
        &client,
        &registry_url, 
        address.clone()
    ).await?;

    let mut worker_id = registration.worker_id;

    tracing::info!("worker registered: id={}, ttl={}s", worker_id, registration.ttl_secs);

    //i am calling this here as engine initialization, even though there is no real engine here right now.
    worker_state.ready.store(true, Ordering::Relaxed);

    // start heartbeat loop
    let heartbeat_interval = time::Duration::from_secs((registration.ttl_secs / 3).max(1));

    let mut ticker = time::interval(heartbeat_interval);

    loop {

        tokio::select!{
            _ = tokio::signal::ctrl_c() => {

                tracing::info!("Shutting down worker {}", worker_id);

                let _ = client
                    .delete(format!("{}/worker/{}", registry_url, worker_id))
                    .send()
                    .await?;
                    // .error_for_status()?;

                break;
            }

            _ = ticker.tick() => {

                let response = client
                    .post(format!("{}/heartbeat/{}", registry_url, worker_id))
                    .send()
                    .await;
                //here i am using await only instead of await?.error_for_status, becaues i want to handle the response according to the Result;

                match response {

                    Ok(response) if response.status() == reqwest::StatusCode::NOT_FOUND => {
                        // re register the worker again
                        // and then again send the heartbeat
                        tracing::info!("Worker registration lost. Registering again...");

                        registration = register_worker(&client, &registry_url, address.clone())
                            .await?;

                        worker_id = registration.worker_id;

                        tracing::info!("worker registered again with id ={}", worker_id);

                        ticker = time::interval(time::Duration::from_secs((registration.ttl_secs / 3).max(1)));
                   }

                    Ok(response) if response.status().is_success() => {

                        tracing::info!("Heartbeat sent: worker id = {}", worker_id);
                    }

                    Ok(response) => {

                        tracing::error!("Heartbeat failed: {}", response.status());
                    }

                    Err(error) => {

                        tracing::error!("Heartbeat request failed: {}", error);
                    }
                    };
                },
        }
    }

    Ok(())
}

async fn create_router(state: WorkerState) -> Router {

    Router::new()
        .route("/generate", post(generate))
        .route("/health", get(health))
        .route("/ready", get(ready))
        .with_state(state)
}

async fn generate(
    Json(req): Json<ChatRequest>,
) -> Response {

    let prompt = req
        .messages
        .last()    
        .map_or_default(|msg| msg.content.clone());

    let max_tokens = req
        .max_tokens
        .unwrap();

    let mut tokens = spawn_generate(prompt, max_tokens);

    let output = stream! {

        while let Some(token) = tokens.recv().await {
            let event = TokenEvent::Token{ text : token };

            let mut line = serde_json::to_string(&event).unwrap();
            line.push('\n');

            yield Ok::<_, Infallible>(body::Bytes::from(line))
        }

        let event = TokenEvent::Done{ finish_reason : "stop".to_string() }; 

        let mut line = serde_json::to_string(&event).unwrap();
        line.push('\n');
        
        yield Ok::<_, Infallible>(body::Bytes::from(line))
    };
    
    //now engine will respond with {type: token, text: hello}
    Response::builder()
        .header(header::CONTENT_TYPE, "application/x-ndjson")
        .body(Body::from_stream(output))
        .unwrap()
}

async fn register_worker(
    client: & Client,
    registry_url: &String,
    address: String,
) -> Result<RegisterResponse, Box<dyn std::error::Error>> {

    let request = RegisterRequest {
        address: address,
        model: "fake".to_string(),
    };

    let response = client
        .post(format!("{}/register", registry_url))
        .json(&request)
        .send()
        .await?
        .error_for_status()?;
    //use error_for_status because .await? will always return Ok(Response), even if the server fails with status code 404 not found.
    //so when this response with let say 404 error is passed to the json in the next line, then it will get confused. so to distinguish
    //even between the server sent responses, we use this.

    let register_response= response.json::<RegisterResponse>().await?;

    Ok(register_response)
}

async fn health() -> (StatusCode, Json<Value>) {
    (StatusCode::OK, Json(json!({"status": "ok"})))
}

async fn ready(
    State(state): State<WorkerState>,
) -> StatusCode {

    let ready_flag = state.ready.load(Ordering::Relaxed);

    if ready_flag {
        return StatusCode::OK;
    }

    return StatusCode::SERVICE_UNAVAILABLE;
}