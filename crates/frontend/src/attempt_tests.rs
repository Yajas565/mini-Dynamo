use common::{discovery::WorkerView, protocol::{ChatRequest, Message}, worker_protocol::TokenEvent};
use reqwest::{StatusCode, Client};
use axum::{Router, routing::post};
use futures_util::StreamExt;
use crate::attempt::try_worker;


async fn create_worker(
    status: StatusCode,
    body: &'static str,
) -> String {

    let app = Router::new()
        .route("/generate", post(async move || {
            //in axum (Statuscode, T) implements intoresponse. so axum takes the first element as HTTP status
            // and the second element as the response.
            (status, body) 
        }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

    let address = listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        axum::serve(listener, app)
        .await
        .unwrap();
    });

    address
}

#[tokio::test]
async fn receive_first_token_and_remaining_stream() {

    let body = concat!(
        "{\"type\":\"token\",\"text\":\"Hello\"}\n",
        "{\"type\":\"token\",\"text\":\" world\"}\n",
        "{\"type\":\"done\",\"finish_reason\":\"stop\"}\n"
    );

    let address = create_worker(
        StatusCode::OK,
        body,
    ).await;

    let worker = WorkerView{
        worker_id: 1,
        address: address,
        model: "fake".to_string(),
    };

    let req = ChatRequest
    {
        model: "fake-1".to_string(),
        messages: vec![
           Message{
            role: "user".to_string(),
            content: "Hello".to_string(),
           } 
        ],
        stream: true,
        max_tokens: Some(10),
    };

    let client = Client::new();

    let(first_event, mut rest_stream) = try_worker(
        &client,
        &worker,
        &req,
    )
    .await
    .unwrap();

    assert_eq!(
        first_event,
        TokenEvent::Token {text: "Hello".to_string()}
    );

    let second_event = rest_stream.next().await.unwrap().unwrap();

    assert_eq!(
        second_event,
        TokenEvent::Token {text: " world".to_string()}
    );

    let third_event = rest_stream.next().await.unwrap().unwrap();

    assert_eq!(
        third_event,
        TokenEvent::Done {finish_reason: "stop".to_string()}
    );

   
}