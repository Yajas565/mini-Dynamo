use common::{worker_protocol::{TokenEvent}, discovery::WorkerView};
use router::load::LoadTracker;
use router::policy::RoutingPolicy;
use std::sync::Arc;
use tokio::sync::watch;
use axum::{body::Body, extract::{Json, State}, response::{IntoResponse, Response, Sse}};
use reqwest::{Client, StatusCode, header};
use async_stream::stream;
use futures_util::StreamExt;
use crate::line_splitter::LineSplitter;
use common::protocol::{ChunkChoice, Delta, ChatChunk, ChatRequest};
use axum::response::sse::Event;
use std::convert::Infallible;

#[derive(Clone)]
pub struct AppState {
    pub load: LoadTracker,
    pub policy: Arc<dyn RoutingPolicy>,
    pub workers: watch::Receiver<Vec<WorkerView>>,
    pub client: Client,
}

pub async fn generate(
    State(state): State<AppState>,
    Json(req): Json<ChatRequest>,
) -> Response {

    let workers = state.workers.borrow().clone();

    let worker = match state.policy.pick(&workers, &state.load) {
        Some(worker) => worker,
        None => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };

    let guard = state.load.acquire(worker.worker_id);

    let response = match state.client 
        .post(format!("http://{}/generate", worker.address))
        .json(&req)
        .send()
        .await

    {
        Ok(response) => response,
        Err(err) => {
            tracing::error!("Worker request failed: {}", err);

            return StatusCode::BAD_GATEWAY.into_response()
        }
    };

    if !response.status().is_success() {
        tracing::error!("Worker returned status: {}", response.status());

        return StatusCode::BAD_GATEWAY.into_response()
    }

    let mut upstream = response.bytes_stream();

    let chat_id = format!("chatcmpl-{}", uuid::Uuid::new_v4());

    let output = stream!{

        let mut line_splitter = LineSplitter::default();

        let _guard = guard;

        let role_chunk = ChatChunk {
            id: chat_id.clone(),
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

        yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&role_chunk).unwrap()));
            
        while let Some(chunk) = upstream.next().await {

            let chunk = match chunk {
                Ok(chunk) => chunk,
                Err(error) => {
                    tracing::error!("error in streaming: {}", error);
                    break;
                }            };

            for line in line_splitter.push(&chunk) {

                let event: TokenEvent = match serde_json::from_str(&line) {
                    Ok(event) => event,
                    Err(error) => {
                        tracing::error!("invalid worker event");
                        continue;
                    }
                };

                match event {
                    TokenEvent::Token {text} => {

                        let chunk = ChatChunk {
                            id: chat_id.clone(),
                            object: "chat.completion.chunk".to_string(),
                            choices: vec![
                                ChunkChoice {
                                    index: 0, 
                                    delta: Delta {
                                        role: None,
                                        content: Some(text),
                                    },
                                    finish_reason: None,
                                    }
                                ],
                            };

                        yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&chunk).unwrap()));
                    },
                    TokenEvent::Done {finish_reason} => {

                        let final_chunk = ChatChunk {
                            id: chat_id.clone(),
                            object: "chat.completion.chunk".to_string(),
                            choices: vec![
                                ChunkChoice {
                                    index: 0, 
                                    delta: Delta {
                                        role: None,
                                        content: None,
                                    },
                                    finish_reason: Some(finish_reason),
                                    }
                                ],
                            };

                        yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&final_chunk).unwrap()));

                        yield Ok::<Event, Infallible>(Event::default().data("[DONE]"));

                        return;
                    },
                };
           }
        }
   };

    Sse::new(output).into_response()
}