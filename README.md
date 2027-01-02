# Mini Dynamo


## Overview

A distributed LLM inference system in Rust (and a little Python), inspired by [NVIDIA Dynamo](https://github.com/ai-dynamo/dynamo).

Mini Dynamo rebuilds Dynamo's core ideas : a tokenizing HTTP frontend, worker registration with heartbeat leases, round-robin / least-loaded / **KV-cache-aware routing**, a request lifecycle with cancellation, deadlines, backpressure and migration, and **prefill/decode disaggregation** with KV transfer. 

## Components
- Frontend
- Registry
- Worker
- Router

## Features
- Worker registration
- Heartbeat mechanism
- Service discovery
- Round Robin routing
- Least Loaded routing
- Streaming generation
- Non-streaming generation
- Worker failure detection
- Retry mechanism

## Architecture Diagram

<p align="center">
<img src="docs/claude_generated/request-flow.png" alt="Mini Dynamo request flow" width="75%" />
</p>

## Project Structure

```
.
├── Cargo.lock
├── Cargo.toml
├── crates
│   ├── common
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── discovery.rs
│   │       ├── lib.rs
│   │       ├── protocol.rs
│   │       └── worker_protocol.rs
│   ├── frontend
│   │   ├── Cargo.toml
│   │   ├── src
│   │   │   ├── attempt.rs
│   │   │   ├── attempt_tests.rs
│   │   │   ├── discovery.rs
│   │   │   ├── lib.rs
│   │   │   ├── line_splitter.rs
│   │   │   ├── line_splitter_tests.rs
│   │   │   ├── main.rs
│   │   │   └── proxy.rs
│   │   └── tests
│   │       └── failures.rs
│   ├── registry
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── http.rs
│   │       ├── main.rs
│   │       ├── registry.rs
│   │       └── registry_tests.rs
│   ├── router
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── health.rs
│   │       ├── lib.rs
│   │       ├── load.rs
│   │       ├── load_tests.rs
│   │       ├── policy.rs
│   │       └── policy_tests.rs
│   └── worker
│       ├── Cargo.toml
│       └── src
│           ├── engine.rs
│           └── main.rs
├── notes.md
└── README.md
```
## Crate Responsibilities

| Crate | Responsibility |
| :--- | :--- |
| `common` | Shared protocols, discovery types, and worker communication structures. |
| `frontend` | Client API, request proxying, streaming, and retry handling. |
| `registry` | Worker registration, heartbeat tracking, and service discovery. |
| `router` | Worker selection policies and load tracking. |
| `worker` | Worker lifecycle, registration, heartbeat, and generation. |

## Requirements

* Rust toolchain
* Tokio asynchronous runtime

## Installation

Clone the repository:

```bash
git clone https://github.com/Yajas565/mini-Dynamo.git
cd mini-Dynamo
```

Build the Rust workspace:

```bash
cargo build
```

## Running the Project

Start the registry:

```bash
RUST_LOG=info cargo run -p registry
```

Start a worker:

```bash
RUST_LOG=info cargo run -p worker -- 4001
```

Start additional workers using different ports:

```bash
RUST_LOG=info cargo run -p worker -- 4002
```
```bash
RUST_LOG=info cargo run -p worker -- 4003
```

Start the frontend:

```bash
RUST_LOG=info cargo run -p frontend
```

The frontend exposes the client-facing generation endpoint on:

```bash
http://127.0.0.1:3000
```

## API Usage

### Generate Text

Endpoint:

```bash
POST /generate
```

Example request:

```bash
curl -N -X POST http://127.0.0.1:3000/generate \
  -H "Content-Type: application/json" \
  -H "Accept: text/event-stream" \
  -d '{
    "model": "fake",
    "messages": [
      {
        "role": "user",
        "content": "Hello"
      }
    ],
    "stream": true
    "max_tokens": 5
  }'
```

## Configuration

The project currently uses command-line arguments and component-level configuration.

* Worker listening port.

* Frontend listening address.

* Registry address.

* Worker heartbeat interval.

* Worker registration TTL.

* Routing policy.

* Retry limit.

## Failure Handling

Mini-Dynamo implements worker failure handling to improve request reliability.

The main mechanisms include:

1. Heartbeat Monitoring: Workers periodically send heartbeat updates to the registry.

2. Worker Discovery: The frontend discovers available workers through the registry.

3. Load Tracking: The router tracks in-flight requests to support load-aware worker selection.

4. Attempt Handling: Before committing to a worker response, the frontend checks whether the worker successfully starts responding.

5. Retry Mechanism: If a worker fails before the first token is delivered, the frontend can select another worker and retry the request.

6. Post-Token Failure: If a worker fails after streaming has started, the frontend reports the failure instead of restarting the response and duplicating already-delivered tokens.

## Testing

Run the Rust tests:

```bash
cargo test
```

The project includes tests for individual components and integration-level behavior.

Important testing areas include:

* Worker registration and discovery.

* Registry behavior.

* Round Robin routing.

* Least Loaded routing.

* Load tracking.

* Streaming response handling.

* Worker failure and retry behavior.

