mod engine;
use crate::engine::spawn_generate;
use async_stream::stream;
use axum::{extract::Json, response::Sse, Router, routing::{post, get}};
use serde::Deserialize;
use axum::response::sse::Event;
use std::convert::Infallible;
use futures::Stream;


#[derive(Deserialize)]
struct GenerateRequest {
    prompt: String,
    max_tokens: u32,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let port: u64= std::env::args()
        .nth(1)
        .expect("no argument passed")
        .parse()?;

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port))
        .await
        .expect("server failed");

    let app = create_router().await;

    axum::serve(listener, app)
        .await
        .unwrap();

    Ok(())
}

async fn create_router() -> Router {
    Router::new()
        .route("/generate", post(generate))
}

async fn generate(
    Json(req): Json<GenerateRequest>,
) -> Sse<impl Stream<Item=Result<Event, Infallible>>>{
    
    let mut receiver = spawn_generate(req.prompt, req.max_tokens);

    let output = stream! {
        while let Some(token) = receiver.recv().await {
            yield Ok(Event::default().data(token))
        }
    };

   Sse::new(output) 
}