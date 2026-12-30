use serde::{Deserialize, Serialize};

/* chat request 
{
    "model": "fake-1",
    "messages": [
        {
            "role": "user",
            "content": "hello there friend"
        }
    ],
    "stream": true,
    "max_tokens": 100
}

chat response   
{
  "id": "chatcmpl-123",
  "object": "chat.completion.chunk",
  "choices": [
    {
      "index": 0,
      "delta": {
        "content": null
        "role": "assistant"
      },
      "finish_reason": null
    }
  ]
}
*/


#[derive(Deserialize, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub stream: bool,
    pub max_tokens: Option<u32>,
}


#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
}


#[derive(Serialize)]
pub struct ChatChunk {
    pub id: String,
    pub object: String,
    pub choices: Vec<ChunkChoice>,
}


#[derive(Serialize)]
pub struct ChunkChoice {
    pub index: u32,
    pub delta: Delta,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
}


#[derive(Serialize)]
pub struct Delta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_role_chunk() {
        let chunk = ChatChunk {
            id: "chatcmpl-123".to_string(),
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

        let json = serde_json::to_string(&chunk).unwrap();

        assert_eq!(json, r#"{"id":"chatcmpl-123","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"role":"assistant"}}]}"#)
    }

    #[test]
    fn serialize_content_chunk() {
        let chunk = ChatChunk {
            id: "chatcmpl-123".to_string(),
            object: "chat.completion.chunk".to_string(),
            choices: vec![
                ChunkChoice {
                    index: 0,
                    delta: Delta {
                        role: None,
                        content: Some("Hello".to_string()),
                    },
                    finish_reason: None,
                }
            ],
        };

        let json = serde_json::to_string(&chunk).unwrap();

        assert_eq!(json, r#"{"id":"chatcmpl-123","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"content":"Hello"}}]}"#)
    }

    #[test]
    fn serialize_stop_chunk() {
        let chunk = ChatChunk {
            id: "chatcmpl-123".to_string(),
            object: "chat.completion.chunk".to_string(),
            choices: vec![
                ChunkChoice {
                    index: 0,
                    delta: Delta {
                        role: None,
                        content: None,
                    },
                    finish_reason: Some("stop".to_string()),
                }
            ],
        };

        let json = serde_json::to_string(&chunk).unwrap();

        assert_eq!(json, r#"{"id":"chatcmpl-123","object":"chat.completion.chunk","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#)
    }
}