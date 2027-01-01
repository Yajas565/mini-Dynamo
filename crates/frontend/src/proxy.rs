use common::{worker_protocol::{TokenEvent}, discovery::WorkerView};
use router::{health::WorkerHealth, load::{InflightGuard, LoadTracker}};
use router::policy::RoutingPolicy;
use std::sync::Arc;
use axum::{body::{Body, Bytes}, extract::{Json, State}, response::{IntoResponse, Response, Sse}};
use reqwest::{StatusCode, header};
use async_stream::stream;
use futures_util::StreamExt;
use crate::{attempt::{AttemptError, TokenStream, try_worker}};
use common::protocol::{ChunkChoice, Delta, ChatChunk, ChatRequest};
use axum::response::sse::Event;
use std::convert::Infallible;
use crate::AppState;



pub fn select_worker(
    attempted: &[u64],
    workers: &[WorkerView],
    load: &LoadTracker,
    health: &WorkerHealth,
    policy: Arc<dyn RoutingPolicy>,
) -> Option<WorkerView> {

    let available:Vec<WorkerView> = workers
        .iter()
        .filter(|worker| !attempted.contains(&worker.worker_id) && health.is_available(worker.worker_id))
        .cloned()
        .collect();

    //if no worker is available because all are cooling down, we will anyway take the workers from the available workers.
    let workers: Vec<WorkerView> = if available.is_empty() {

        workers
        .iter()
        .filter(|worker| !attempted.contains(&worker.worker_id))
        .cloned()
        .collect()
    }
    else {
        available
    };

    policy.pick(&workers, &load)
}


async fn select_and_attempt(
    state: AppState,
    req: ChatRequest,
) -> Result<(TokenEvent, TokenStream, InflightGuard), StatusCode> {
    let workers = state.workers.borrow().clone();

    let mut attempted = Vec::new();

    for _ in 0..3 {

        let worker = match select_worker(
            &attempted,
            &workers,
            &state.load,
            &state.health,
            state.policy.clone(),
        )
        {
            Some(worker) => worker,

            None => break,
        };

        attempted.push(worker.worker_id);

        tracing::info!("Attempting worker {}", worker.worker_id);
        
        let guard = state.load.acquire(worker.worker_id);

        match try_worker(&state.client, &worker, &req).await
        {

            Ok((first_event, token_stream)) => {
                
                return Ok((first_event, token_stream, guard));
            }

            Err(error) => {
                
                tracing::error!("worker {} failed: {:?}", worker.worker_id, error);

                match error {

                    AttemptError::BadStatus(status) => {

                        if status.is_client_error() {
                            //i am returning on the 4xx status immediately, because there is no benefit
                            //in again trying a wrong client request, this will going to give the same response
                            //for any other worker as well.
                            return Err(status);
                        }

                        if status.is_server_error() {

                            state.health.mark_failed(worker.worker_id);

                            continue;
                        }

                        return Err(status);
                    }

                    AttemptError::Connect|
                    AttemptError::EndedEarly|
                    AttemptError::Timeout => {

                        state.health.mark_failed(worker.worker_id);

                        continue;
                    }
                }
            }
        }
    }

    Err(StatusCode::BAD_GATEWAY)
}


pub async fn generate(
    State(state): State<AppState>,
    Json(req): Json<ChatRequest>,
) -> Response {

    tracing::info!("entered generate");

    let streaming = req.stream;

    let (first_event, mut token_stream, inflight_guard) = match select_and_attempt(state, req).await
    {
        Ok(result) => result,

        Err(status) => {
            tracing::error!("Worker request failed");

            return status.into_response();
        }
    };

    let chat_id = format!("chatcmpl-{}", uuid::Uuid::new_v4());

    if !streaming {

        let attempt = 0;

        const MAX_ATTEMPTS: u32 = 3;

        // while attempt < MAX_ATTEMPTS {


        let mut content = String::new();

        let _guard = inflight_guard;

        let mut finish_reason: Option<String> = None ;

        match first_event {

            TokenEvent::Token {text} => {
                
                content.push_str(&text);
            }

            TokenEvent::Done {finish_reason: reason} => {

                finish_reason = Some(reason);
           }
        };


        while finish_reason.is_none(){

            match token_stream.next().await {

                Some(Ok(event)) => {

                    match event {
                        TokenEvent::Token {text} => {

                            content.push_str(&text);
                        },

                        TokenEvent::Done {finish_reason: reason} => {

                            finish_reason = Some(reason);
                       },
                    }
                }

                Some(Err(error)) => {

                    tracing::error!("error occured while streaming: {:?}", error);

                    let body = Body::from(r#"{"error": {"message": "worker failed", "type": "server error"} }"#);

                    return  Response::builder()
                            .status(StatusCode::BAD_GATEWAY)
                            .header(header::CONTENT_TYPE, "application/json")
                            .body(body)
                            .unwrap()   
                }

                None => {

                    tracing::error!("worker stream ended without Done event");

                    let body = Body::from(r#"{"error": {"message": "worker failed", "type": "server error"} }"#);

                    return  Response::builder()
                            .status(StatusCode::BAD_GATEWAY)
                            .header(header::CONTENT_TYPE, "application/json")
                            .body(body)
                            .unwrap()   
                }
            }
        }

        let final_content = ChatChunk {
            id: chat_id.clone(),
            object: "chat.completion.chunk".to_string(),
            choices: vec![
                ChunkChoice {
                    index: 0, 
                    delta: Delta {
                        role: Some("assistant".to_string()),
                        content: Some(content),
                    },
                    finish_reason: finish_reason,
                    }
                ],
        };

        let body = Body::from(serde_json::to_string(&final_content).unwrap());

        return Response::builder()
               .status(StatusCode::OK)
               .header(header::CONTENT_TYPE, "application/json")
               .body(body)
               .unwrap();
    }


    let  output = stream!{

        let _guard = inflight_guard;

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

        match first_event {

            TokenEvent::Token {text} => {

                let first_chunk = ChatChunk {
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

                yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&first_chunk).unwrap()));
            }

            TokenEvent::Done {finish_reason} => {

                let last_chunk = ChatChunk {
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

                yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&last_chunk).unwrap()));

                return ;
            }
        }

        loop {
            match token_stream.next().await {

                Some(Ok(event)) => {

                    match event {
                        TokenEvent::Token {text} => {

                            let event = ChatChunk {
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

                            yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&event).unwrap()));
                        },

                        TokenEvent::Done {finish_reason} => {

                            let final_event = ChatChunk {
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

                            yield Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&final_event).unwrap()));

                            yield Ok::<Event, Infallible>(Event::default().data("[DONE]"));

                            return;
                        },
                    }
                }

                Some(Err(error)) => {

                    tracing::error!("error occured while streaming: {:?}", error);

                    yield Ok::<Event, Infallible>(Event::default().data(r#"{"error": {"message": "worker failed", "type": "server error"} }"#));

                    return 
                }

                None => {

                    tracing::error!("worker stream ended without Done event");

                    yield Ok::<Event, Infallible>(Event::default().data(r#"{"error": {"message": "worker failed", "type": "server error"} }"#));

                    return
                }
            }
        }
    };
 
    Sse::new(output).into_response()
}



