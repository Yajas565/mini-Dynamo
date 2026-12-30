use serde::{Deserialize, Serialize};

// #[derive(Deserialize, Serialize, Clone)]
// pub struct GenerateRequest {
//     pub prompt: String,
//     pub max_tokens: u32,
// }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TokenEvent {
    Token {
        text: String
    },

    Done {
        finish_reason: String,
    }
}