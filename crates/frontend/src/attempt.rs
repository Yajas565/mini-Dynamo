use std::{pin::Pin};
use futures::{Stream, StreamExt};
use reqwest::{StatusCode, Client};
use async_stream::stream;
use common::{discovery::WorkerView, protocol::ChatRequest, worker_protocol::TokenEvent};
use crate::line_splitter::LineSplitter;


#[derive(Debug)]
pub enum AttemptError {
    Connect, //failed to establish connection with the worker
    BadStatus(StatusCode), //worker returned an unsuccessfull HTTP response
    Timeout, //worker failed to generate the first event in time
    EndedEarly, //worker closed its stream without sending an event
}

pub type TokenStream = Pin<Box<dyn Stream<Item = Result<TokenEvent, AttemptError>> + Send>>;


pub async fn try_worker(
    client: &Client,
    worker: &WorkerView,
    req: &ChatRequest,
) -> Result<(TokenEvent, TokenStream), AttemptError> {
    //this will return the first event as well as the rest of the stream.
    //before trying another worker it will first check if the first event 
    //came or not before deciding whether to go for another worker.
    
    let response = client    
        .post(format!("http://{}/generate", worker.address))
        .json(req)
        .send()
        .await
        .map_err(|err| {
            if err.is_timeout() {
                AttemptError::Timeout
            }
            else {
                AttemptError::Connect
            }
        })?;

    //checking whether the request is success or not
    if !response.status().is_success() {
        
        //it can also return 4xx in the BadStatus, so i have to handle this 4xx
        //because it is non retryable.~
        return Err(AttemptError::BadStatus(response.status()));
    }

    let mut upstream = response.bytes_stream();

    let output = stream! {

        let mut splitter = LineSplitter::default();

        loop {

            let next_chunk = tokio::time::timeout(
                tokio::time::Duration::from_secs(10),
                upstream.next()
            )
            .await;

            let chunk = match next_chunk {
                Err(_) => {
                    yield Err(AttemptError::Timeout);
                    return;
                },

                Ok(None) => {
                    yield Err(AttemptError::EndedEarly);
                    return;
                } ,

                Ok(Some(Err(_))) => {
                    yield Err(AttemptError::Connect);
                    return;
                } ,

                Ok(Some(Ok(chunk))) => chunk,
            };
            
            for line in splitter.push(&chunk) {

                if line.is_empty() {
                    continue;
                }

                let event: TokenEvent = match serde_json::from_str(&line) {
                    Ok(event) => event,
                    Err(_) => {
                        yield Err(AttemptError::EndedEarly);
                        return;
                    }
                };

                let is_done = matches!(event, TokenEvent::Done{..});

                yield Ok(event);

                if is_done {
                    return;
                }
            }
        }
    };


    let mut token_stream: TokenStream = Box::pin(output);

    let first_event = tokio::time::timeout(
        tokio::time::Duration::from_secs(5), 
        token_stream.next()
    )
    .await
    .map_err(|_| AttemptError::Timeout)?
    .ok_or(AttemptError::EndedEarly)??;

    Ok((first_event, token_stream))
    
}


#[cfg(test)]
#[path = "attempt_tests.rs"]
mod tests;