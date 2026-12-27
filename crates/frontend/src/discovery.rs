use tokio::sync::{watch::{Receiver, self}};
use reqwest::Client;
use common::discovery::WorkerView;
use tokio::time::{interval, Duration};


pub async fn spawn_discovery(
    client: Client,
    registry_url: String,
) -> Receiver<Vec<WorkerView>> {

    let (tx, rx) = watch::channel(Vec::new());

    tokio::spawn(async move {

        let mut ticker = interval(Duration::from_secs(1));

        loop {
            ticker.tick().await;

            let result = client
                .get(format!("{}/workers", registry_url))
                .send()
                .await;

            match result {

                Ok(response) if response.status().is_success() => {

                    match response.json::<Vec<WorkerView>>().await {

                        Ok(workers) => {
                            let _ = tx.send(workers);
                        }

                        Err(error) => {
                            tracing::error!("Failed to parse the worker list: {}", error);
                        }
                    }
                }

                Ok(response) => {

                    tracing::error!("Registry returned status: {}", response.status());
                }

                Err(error) => {

                    tracing::error!("failed to contact the registry: {}", error);
                } 

            }
        }
    });

    rx
}