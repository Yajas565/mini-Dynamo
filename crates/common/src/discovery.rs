use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RegisterRequest {
    pub address: String,
    pub model: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RegisterResponse {
    pub worker_id: u64,
    pub ttl_secs: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkerView {
    pub worker_id: u64,
    pub address: String,
    pub model: String,
}