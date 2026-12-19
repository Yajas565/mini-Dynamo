use async_stream::stream;
use futures::Stream;


// fake engine generation
pub fn generate(prompt: String, max_tokens: u32) -> impl Stream<Item = String>{
    let response = "this is a fake inference engine. so dont take it seriously.";
    
    let words: Vec<String> = response
        .split_whitespace()
        .map(|word| format!("{} ", word))
        .collect();


    stream!{
        for word in words.into_iter().take(max_tokens as usize) {
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

            yield word
        }
    }
}