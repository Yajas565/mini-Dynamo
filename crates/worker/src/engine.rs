use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};
use tokio::task::JoinHandle;


// fake token generator
pub fn spawn_generate(prompt: String, max_tokens: u32) -> mpsc::Receiver<String> {

    let (rx, _handler) = generate_testing(prompt, max_tokens);

    rx
}


// this method will return both the receiver and the JoinHandle, made for testing purpose only.
pub fn generate_testing(prompt: String, max_tokens: u32) -> (mpsc::Receiver<String>, JoinHandle<()>) {
    let response = "this is a fake inference engine. so dont take it seriously.";
    
    let (tx, rx) = mpsc::channel::<String>(16);

    let handle = tokio::spawn(async move {
        let words: Vec<String> = response
            .split_whitespace()
            .map(|word| format!("{} ", word))
            .collect();


        for word in words.into_iter().take(max_tokens as usize) {
            tokio::select! {
                _ = tx.closed() => {
                    tracing::info!("generation cancelled, receiver closed");
                    return;
                },
                _ = sleep(Duration::from_millis(1000)) => {},
            };

            if tx.send(word).await.is_err() {
                tracing::info!("client disconnected, stopping generation");
                return;
            }

            tracing::info!("generated a token");
        }
    });

    (rx, handle)
}


// unit testing 
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::timeout;

    #[tokio::test(start_paused = true)]
    async fn generate_exact_tokens() {
        let (mut rx, _) = generate_testing("hello".to_string(), 5);

        let mut tokens = Vec::new();

        while let Some(token) = rx.recv().await {
            tokens.push(token);
        }

        assert_eq!(tokens.len(), 5);
    }


    #[tokio::test(start_paused = true)]
    async fn cancellation_stops_generation() {
        let (mut rx, handle) = generate_testing("hello".to_string(), 5);

        let token1 = rx.recv().await.unwrap();
        let token2 = rx.recv().await.unwrap();

        assert!(!token1.is_empty());
        assert!(!token2.is_empty());

        drop(rx);

        timeout(Duration::from_secs(1), handle)
            .await
            .expect("the engine did not stop")
            .expect("engine task panicked");
    }
}