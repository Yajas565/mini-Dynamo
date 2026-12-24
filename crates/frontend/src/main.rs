mod engine;
mod discovery;
use common::protocol;

use std::sync::atomic::{AtomicU64, Ordering};
use tracing::instrument;
use axum::{Router, routing::post, extract::Json, response::Sse, response::{Response, IntoResponse}};
use axum::response::sse::Event;
use std::convert::Infallible;
use std::net::SocketAddr;
use async_stream::stream;
use futures::StreamExt;
use protocol::{ChatChunk, ChatRequest, ChunkChoice, Delta};
use engine::generate;
use tokio_stream::wrappers::ReceiverStream;

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let app = Router::new()
        .route("/v1/chat/completions", post(chat_completions));

    let address = SocketAddr::from(([127,0,0,1], 3000));

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .unwrap();

    tracing::info!(%address, "server listening");

    axum::serve(listener, app)
    .await
    .unwrap();
}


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

