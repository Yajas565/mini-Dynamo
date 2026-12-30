mod proxy;
mod line_splitter;
mod discovery;
mod attempt;
use core::time;
use std::sync::atomic::{AtomicU64, Ordering};
use axum::{Router, routing::post, extract::Json, response::Sse, response::{Response, IntoResponse}};
use axum::response::sse::Event;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use async_stream::stream;
use futures::StreamExt;
use crate::proxy::{AppState, generate};
use router::{health::WorkerHealth, load::LoadTracker, policy::{LeastLoaded, RoundRobin, RoutingPolicy}};
use crate::discovery::spawn_discovery;
use reqwest::Client;

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);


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

    let app = Router::new()
        .route("/generate", post(generate))
        .with_state(state);

    let address = SocketAddr::from(([127,0,0,1], 3000));

    let listener = tokio::net::TcpListener::bind(address)
        .await?;

    tracing::info!("Frontend server listening on port 3000");

    axum::serve(listener, app)
    .await?;

    Ok(())
}

/* 
#[tracing::instrument(skip(data), fields(request_id))]
async fn chat_completions(
    Json(data): Json<ChatRequest>
) -> Response {
    let request_id = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);

    tracing::Span::current()
        .record("request_id", tracing::field::display(request_id));

    tracing::info!("request started");
    
    let prompt = data
        .messages
        .last()
        .map_or_default(|msg| msg.content.clone());

    let max_tokens = data
        .max_tokens
        .unwrap();

    let receiver = generate(prompt, max_tokens);
    let mut tokens = ReceiverStream::new(receiver);

    if !data.stream {
        let mut output = String::new();

        let mut token_count = 0;

        while let Some(token) = tokens.next().await {
            output.push_str(&token);
            token_count += 1;
        }

        tracing::info!(
            request_id,
            token_count,
            "generation finished",
        );

        let response = serde_json::json!({
            "id": "chatcmpl-fake",
            "object": "chat.completion",
            "choices": [
                {
                    "index": "0", 
                    "delta": {
                        "role": "assistant",
                        "content": output,
                        },
                    "finish_reason": "stop",
                }
                    ]
           });

        return Json(response).into_response();
    }

    let output = stream!(
        let chat_chunk = ChatChunk {
            id: "chatcmpl-123".to_string(),
            object: "chat.completion.chunk".to_string(),
            choices: vec![
                ChunkChoice {
                    index: 0, 
                    delta: Delta {
                        role: Some("assistant".to_string()),
                        content: None,
                    },
                    finish_reason: None,
                    }
                ],
            };

        yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&chat_chunk).unwrap()));

        let mut token_count = 0;

        while let Some(token) = tokens.next().await {
            token_count += 1;

            tracing::info!(
                request_id,
                token_count,
                "generated token",
            );

            let chunk = ChatChunk {
                id: "chatcmpl-123".to_string(),
                object: "chat.completion.chunk".to_string(),
                choices: vec![
                    ChunkChoice {
                        index: 0, 
                        delta: Delta {
                            role: None,
                            content: Some(token),
                        },
                        finish_reason: None,
                        }
                    ],
                };

            yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&chunk).unwrap()));
        }

        tracing::info!(
            request_id,
            token_count,
            "generation finished",
        );

        let final_chunk = ChatChunk {
            id: "chatcmpl-123".to_string(),
            object: "chat.completion.chunk".to_string(),
            choices: vec![
                ChunkChoice {
                    index: 0, 
                    delta: Delta {
                        role: None,
                        content: None,
                    },
                    finish_reason: Some("stop".to_string()),
                    }
                ],
            };

        yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&final_chunk).unwrap()));
    );

    Sse::new(output).into_response()

}
*/