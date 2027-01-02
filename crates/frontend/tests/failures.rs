use std::{convert::Infallible, sync::Arc, time::Duration};

use axum::{Router, body::{Body, Bytes}, http::Response, routing::post};
use common::{discovery::WorkerView, protocol::{ChatRequest, Message}};
use frontend::{AppState, build_app};
use futures::stream;
use reqwest::{Client, StatusCode};
use router::{health::WorkerHealth, load::LoadTracker, policy::RoundRobin};
use tokio::sync::watch;



async fn start_healthy_worker() -> String {

    let app = Router::new()
        .route("/generate", post(async move || {
            let body = concat!(
                "{\"type\": \"token\", \"text\": \"Hello\"}\n",
                "{\"type\": \"token\", \"text\": \"there\"}\n",
                "{\"type\": \"done\", \"finish_reason\": \"stop\"}\n",
            );

            Response::builder()
            .status(StatusCode::OK)
            .body(Body::from(body))
            .unwrap()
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

async fn start_failing_worker() -> String {

    let app = Router::new()
        .route("/generate", post(async move || {
            StatusCode::INTERNAL_SERVER_ERROR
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

async fn start_mid_stream_failing_worker() -> String {

    let app = Router::new()
        .route("/generate", post(async move || {
            let chunks = vec![
                Ok::<Bytes, Infallible>(Bytes::from("{\"type\":\"token\",\"text\":\"Hello\"}\n")),
                Ok::<Bytes, Infallible>(Bytes::from("{\"type\":\"token\",\"text\":\"there\"}\n")),
            ];

            let body = Body::from_stream(stream::iter(chunks));

            Response::builder()
            .status(StatusCode::OK)
            .body(body)
            .unwrap()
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

async fn start_silent_worker() -> String {

    let app = Router::new()
        .route("/generate", post(async move || {
            //this stream will never yield or returns, it just hangs here.
            let body = Body::from_stream(stream::pending::<Result<Bytes, Infallible>>());

            Response::builder()
            .status(StatusCode::OK)
            .body(body)
            .unwrap()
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
async fn retries_when_first_worker_fails() {

    //create an address where no worker is listening.
    let failing_worker_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

    let failing_worker_address = failing_worker_listener.local_addr().unwrap().to_string();

    drop(failing_worker_listener);

    //starting the healthy worker
    let healthy_worker_address = start_healthy_worker().await;

    let workers = vec![
        WorkerView {
        worker_id: 1,
        address: failing_worker_address,
        model: "fake".to_string(),
        },

        WorkerView {
        worker_id: 2,
        address: healthy_worker_address,
        model: "fake".to_string(),
        },
    ];

    let (_tx, rx) = watch::channel(workers);

    let state = AppState {
        load: LoadTracker::default(),
        health: WorkerHealth::default(),
        policy: Arc::new(RoundRobin::new()),
        workers: rx,
        client: Client::builder()
            .connect_timeout(Duration::from_secs(1))
            .build()
            .unwrap(),
    };

    //constructing the app state
    let app = build_app(state);

    //making the frontend listener
    let frontend_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

    let frontend_server_address = frontend_listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        axum::serve(frontend_listener, app)
        .await
        .unwrap()
    });


    let request =  ChatRequest {
        model: "fake-1".to_string(),
        messages: vec![
            Message {
                role: "user".to_string(),
                content: "hello there friend".to_string(),
            }
        ],
        stream: true,
        max_tokens: Some(10),
    };

    let response = Client::new()
        .post(format!("http://{}/generate", frontend_server_address))
        .json(&request)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.text().await.unwrap();

    assert!(body.contains("Hello"));
    assert!(body.contains("there"));
    assert!(body.contains("stop"));
}


#[tokio::test]
async fn retries_when_there_is_error_5xx() {
    
    let healthy_worker_address = start_healthy_worker().await;
    let failing_worker_address = start_failing_worker().await;

    let workers = vec![
        WorkerView {
        worker_id: 1,
        address: failing_worker_address,
        model: "fake".to_string(),
        },

        WorkerView {
        worker_id: 2,
        address: healthy_worker_address,
        model: "fake".to_string(),
        },
    ];

    let (_tx, rx) = watch::channel(workers);

    let state = AppState {
        load: LoadTracker::default(),
        health: WorkerHealth::default(),
        policy: Arc::new(RoundRobin::new()),
        workers: rx,
        client: Client::builder()
            .connect_timeout(Duration::from_secs(1))
            .build()
            .unwrap(),
    };

    //constructing the app state
    let app = build_app(state);

    //making the frontend listener
    let frontend_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

    let frontend_server_address = frontend_listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        axum::serve(frontend_listener, app)
        .await
        .unwrap()
    });


    let request =  ChatRequest {
        model: "fake-1".to_string(),
        messages: vec![
            Message {
                role: "user".to_string(),
                content: "hello there friend".to_string(),
            }
        ],
        stream: true,
        max_tokens: Some(10),
    };

    let response = Client::new()
        .post(format!("http://{}/generate", frontend_server_address))
        .json(&request)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.text().await.unwrap();

    assert!(body.contains("Hello"));
    assert!(body.contains("there"));
    assert!(body.contains("stop"));
}


#[tokio::test]
async fn do_not_retry_after_first_token() {
    
    let healthy_worker_address = start_healthy_worker().await;
    let failing_worker_address = start_mid_stream_failing_worker().await;

    let workers = vec![
        WorkerView {
        worker_id: 1,
        address: failing_worker_address,
        model: "fake".to_string(),
        },

        WorkerView {
        worker_id: 2,
        address: healthy_worker_address,
        model: "fake".to_string(),
        },
    ];

    let (_tx, rx) = watch::channel(workers);

    let state = AppState {
        load: LoadTracker::default(),
        health: WorkerHealth::default(),
        policy: Arc::new(RoundRobin::new()),
        workers: rx,
        client: Client::builder()
            .connect_timeout(Duration::from_secs(1))
            .build()
            .unwrap(),
    };

    //constructing the app state
    let app = build_app(state);

    //making the frontend listener
    let frontend_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

    let frontend_server_address = frontend_listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        axum::serve(frontend_listener, app)
        .await
        .unwrap()
    });


    let request =  ChatRequest {
        model: "fake-1".to_string(),
        messages: vec![
            Message {
                role: "user".to_string(),
                content: "hello there friend".to_string(),
            }
        ],
        stream: true,
        max_tokens: Some(10),
    };

    let response = Client::new()
        .post(format!("http://{}/generate", frontend_server_address))
        .json(&request)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.text().await.unwrap();

    assert!(body.contains("Hello"));
    assert!(body.contains("there"));

    assert!(body.contains("worker failed"));
}


#[tokio::test]
async fn retries_when_the_worker_never_sends_first_token() {
    
    let healthy_worker_address = start_healthy_worker().await;
    let silent_worker_address = start_silent_worker().await;

    let workers = vec![
        WorkerView {
        worker_id: 1,
        address: silent_worker_address,
        model: "fake".to_string(),
        },

        WorkerView {
        worker_id: 2,
        address: healthy_worker_address,
        model: "fake".to_string(),
        },
    ];

    let (_tx, rx) = watch::channel(workers);

    let state = AppState {
        load: LoadTracker::default(),
        health: WorkerHealth::default(),
        policy: Arc::new(RoundRobin::new()),
        workers: rx,
        client: Client::builder()
            .connect_timeout(Duration::from_secs(1))
            .build()
            .unwrap(),
    };

    //constructing the app state
    let app = build_app(state);

    //making the frontend listener
    let frontend_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

    let frontend_server_address = frontend_listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        axum::serve(frontend_listener, app)
        .await
        .unwrap()
    });


    let request =  ChatRequest {
        model: "fake-1".to_string(),
        messages: vec![
            Message {
                role: "user".to_string(),
                content: "hello there friend".to_string(),
            }
        ],
        stream: true,
        max_tokens: Some(10),
    };

    let response = Client::new()
        .post(format!("http://{}/generate", frontend_server_address))
        .json(&request)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.text().await.unwrap();

    assert!(body.contains("Hello"));
    assert!(body.contains("there"));
    assert!(body.contains("stop"));

}


#[tokio::test]
async fn retries_even_after_first_token_in_non_streaming() {

    let silent_worker_address = start_silent_worker().await;
    let failing_worker_address1 = start_mid_stream_failing_worker().await;
    let failing_worker_address2 = start_mid_stream_failing_worker().await;
    let healthy_worker_address = start_healthy_worker().await;

    let workers = vec![
        WorkerView {
        worker_id: 1,
        address: silent_worker_address,
        model: "fake".to_string(),
        },

        WorkerView {
        worker_id: 2,
        address: failing_worker_address1,
        model: "fake".to_string(),
        },

        WorkerView {
        worker_id: 3,
        address: failing_worker_address2,
        model: "fake".to_string(),
        },
 
        WorkerView {
        worker_id: 4,
        address: healthy_worker_address,
        model: "fake".to_string(),
        },
    ];

    let (_tx, rx) = watch::channel(workers);

    let state = AppState {
        load: LoadTracker::default(),
        health: WorkerHealth::default(),
        policy: Arc::new(RoundRobin::new()),
        workers: rx,
        client: Client::builder()
            .connect_timeout(Duration::from_secs(1))
            .build()
            .unwrap(),
    };

    //constructing the app state
    let app = build_app(state);

    //making the frontend listener
    let frontend_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

    let frontend_server_address = frontend_listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        axum::serve(frontend_listener, app)
        .await
        .unwrap()
    });

    let request =  ChatRequest {
        model: "fake-1".to_string(),
        messages: vec![
            Message {
                role: "user".to_string(),
                content: "hello there friend".to_string(),
            }
        ],
        stream: false,
        max_tokens: Some(10),
    };

    let response = Client::new()
        .post(format!("http://{}/generate", frontend_server_address))
        .json(&request)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.text().await.unwrap();

    assert!(body.contains("Hello"));
    assert!(body.contains("there"));
    assert!(body.contains("stop"));
}