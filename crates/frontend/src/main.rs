mod engine;
use common::protocol;

use axum::{Router, routing::post, extract::Json, response::Sse, response::{Response, IntoResponse}};
use axum::response::sse::Event;
use std::convert::Infallible;
use std::net::SocketAddr;
use async_stream::stream;
use futures::{Stream, StreamExt};
use protocol::{ChatChunk, ChatRequest, ChunkChoice, Delta};
use engine::generate;


#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/v1/chat/completions", post(chat_completions));

    let address = SocketAddr::from(([127,0,0,1], 3000));

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .unwrap();

    println!("Server listening on {}", address);

    axum::serve(listener, app)
    .await
    .unwrap();
}


async fn chat_completions(
    Json(data): Json<ChatRequest>
) -> Response {
    
    let prompt = data
        .messages
        .last()
        .map_or_default(|msg| msg.content.clone());

    let max_tokens = data
        .max_tokens
        .unwrap();

    let mut tokens = Box::pin(generate(prompt, max_tokens));

    if !data.stream {
        let mut output = String::new();

        while let Some(token) = tokens.next().await {
            output.push_str(&token);
        }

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

        while let Some(token) = tokens.next().await {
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

