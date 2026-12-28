use common::worker_protocol::TokenEvent;

use crate::line_splitter::LineSplitter;


#[test]
fn handles_json_split_accross_chunks() {

    let mut splitter = LineSplitter::default();

    let first = splitter.push(b"{\"type\":\"tok");
    assert!(first.is_empty());

    let second = splitter.push(b"en\",\"text\":\"Hi\"}\n{\"ty");
    assert_eq!(second.len(), 1);

    assert_eq!(second, vec![r#"{"type":"token","text":"Hi"}"#]);

    let third = splitter.push(b"pe\":\"done\",\"finish_reason\":\"stop\"}\n");
    assert_eq!(third, vec![r#"{"type":"done","finish_reason":"stop"}"#]);
}

#[test]
fn handles_multiple_line_in_one_chunk() {

    let mut splitter = LineSplitter::default();

    let lines = splitter.push(b"{\"type\":\"token\",\"text\":\"A\"}\n{\"type\":\"token\",\"text\":\"B\"}\n");

    assert_eq!(lines.len(), 2);
}

#[test]
fn handles_utf8_character_split_across_chunks() {
    let mut splitter = LineSplitter::default();

    let first = splitter.push(b"{\"type\":\"token\",\"text\":\"caf\xc3");
    assert!(first.is_empty());

    let second = splitter.push(b"\xa9\"}\n");

    assert_eq!(second.len(), 1);
    assert_eq!(second, vec![r#"{"type":"token","text":"café"}"#]);
}

#[test]
fn parsed_line_produces_token_event() {

    let mut splitter = LineSplitter::default();

    let lines = splitter.push(b"{\"type\":\"token\",\"text\":\"Hello\"}\n{\"type\":\"done\",\"finish_reason\":\"stop\"}\n");

    let events: Vec<TokenEvent> = lines
        .iter()
        .map(|event| serde_json::from_str(event).unwrap())
        .collect();

    assert_eq!(
        events,
        vec![
            TokenEvent::Token {text: "Hello".to_string()},
            TokenEvent::Done {finish_reason: "stop".to_string()}
        ]
    );
}
