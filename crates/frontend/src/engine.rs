use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

// fake token generator
pub fn generate(prompt: String, max_tokens: u32) -> mpsc::Receiver<String> {
    let response = "this is a fake inference engine. so dont take it seriously.";
    
    let (tx, rx) = mpsc::channel::<String>(16);

    tokio::spawn(async move {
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

    rx
}