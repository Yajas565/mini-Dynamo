# 03 - Technical Architecture

The architecture is concrete enough to start coding any component without guessing how it connects to the others. Diagrams in this file are generated from the data model; the prose explains the reasoning.

## 1. Architecture style

**Hybrid multi-process** ([ADR-001](08-architecture-decisions/ADR-001-architecture-style.md)): one modular `md-frontend` process, N `md-worker` processes, and one Python `md-engine-vllm` sidecar per GPU when real inference is used. No microservices, brokers, databases or Kubernetes. Process boundaries are placed exactly where Dynamo has them (frontend / worker / engine), because those are the boundaries where partial failure, serialization and cancellation become real.

## 2. System context

<!-- GENERATED:layer:L1 -->
_Mini Dynamo as one box with its external actors. Trust boundary: only the Gateway port is meant to be exposed._

```mermaid
flowchart LR
  subgraph G0["Outside"]
    X_CLIENT(["X-CLIENT<br/>Client"])
    X_PROM(["X-PROM<br/>Prometheus"])
  end
  subgraph G1["Mini Dynamo (trust boundary)"]
    CT_01["CT-01<br/>md-frontend"]
    CT_02["CT-02<br/>md-worker"]
    CT_03["CT-03<br/>md-engine-vllm"]
  end
  subgraph G2["Resources"]
    X_GPU(["X-GPU<br/>GPU"])
    X_MODEL(["X-MODEL<br/>Model Storage"])
  end
  X_CLIENT -- "IF-001 HTTP+SSE" --> CT_01
  CT_01 -- "IF-010 request plane" --> CT_02
  CT_02 -- "IF-016/019 control+events" --> CT_01
  CT_02 -- "IF-013 loopback" --> CT_03
  CT_03 -- "IF-014 CUDA via vLLM" --> X_GPU
  CT_03 -- "IF-037 weights" --> X_MODEL
  CT_01 -- "IF-036 tokenizer" --> X_MODEL
  X_PROM -- "IF-029 scrape" --> CT_01
```
<!-- /GENERATED:layer:L1 -->

**Trust boundaries.** Only the Gateway port (:8000) is meant to be reachable by clients. Control (:7000), request-plane (:9000+i), KV-transfer (:9500+i) and sidecar (:8100+i) ports bind to 127.0.0.1 and are unauthenticated (NFR-022). Model files are read-only inputs; `HF_TOKEN` comes from the environment only.

## 3. Container architecture

<!-- GENERATED:layer:L2 -->
_Processes and their protocols._

```mermaid
flowchart LR
  subgraph G0["Clients"]
    X_CLIENT(["X-CLIENT<br/>Client"])
    CT_04["CT-04<br/>md-bench"]
  end
  subgraph G1["Control"]
    CT_01["CT-01<br/>md-frontend"]
  end
  subgraph G2["Workers (x N)"]
    CT_02["CT-02<br/>md-worker"]
  end
  subgraph G3["GPU"]
    CT_03["CT-03<br/>md-engine-vllm"]
    X_GPU(["X-GPU<br/>GPU"])
  end
  X_CLIENT -- "IF-001" --> CT_01
  CT_04 -- "IF-030" --> CT_01
  CT_01 -- "IF-010 TCP frames" --> CT_02
  CT_02 -- "IF-016 TCP control" --> CT_01
  CT_02 -- "IF-026 KV pull" --> CT_02
  CT_02 -- "IF-013 HTTP NDJSON" --> CT_03
  CT_03 -- "IF-014" --> X_GPU
```
<!-- /GENERATED:layer:L2 -->

<!-- GENERATED:containers -->
| ID | Name | Technology | Responsibilities | Entry point | Inputs | Outputs | Protocol | Deployment | Failure behavior |
|---|---|---|---|---|---|---|---|---|---|
| CT-01 | md-frontend | Rust, tokio, axum | HTTP API and SSE streaming, Request validation and tokenization, Request lifecycle, deadlines, cancellation, retry, Worker registry (control plane server), Routing policies including KV-aware routing, Prefill/decode orchestration (later milestone) | crates/md-frontend/src/main.rs (planned) | HTTP requests on :8000, Worker control connections on :7000 | SSE/JSON responses, Request-plane frames to workers, /metrics on :8000 | HTTP/1.1 + SSE (public); length-prefixed JSON frames over TCP (internal) | One process per host. v1 supports exactly one frontend. | Single point of failure in v1. In-flight requests fail; workers keep running and re-register when it returns (RULE-012, NFR-011). |
| CT-02 | md-worker | Rust, tokio | Request-plane server, Admission, bounded queue, backpressure, Engine adapter (mock or vLLM sidecar), Registration, heartbeat, drain, KV transfer service (later milestone) | crates/md-worker/src/main.rs (planned) | Request-plane connections on :9000+N, KV pull connections on :9500+N (disagg) | Token frames, Heartbeats and KV events to the frontend, /metrics on :9100+N | Length-prefixed JSON frames over TCP | N processes per host. Role = aggregated \| prefill \| decode. | Crash ends its request streams (frontend sees a disconnect, FR-012) and its control connection (registry removes it, FR-023). |
| CT-03 | md-engine-vllm | Python 3.11, vLLM AsyncLLM, FastAPI/uvicorn | Load model weights onto one GPU, Run generate/abort on vLLM, Relay vLLM KV events | python/md_engine_vllm/server.py (planned) | HTTP POST /generate (NDJSON stream) on 127.0.0.1 | Token-id NDJSON stream, KV event NDJSON stream | HTTP/1.1 chunked NDJSON on loopback | One per md-worker that uses engine=vllm, same host, pinned by CUDA_VISIBLE_DEVICES. | If it dies the worker's engine health probe fails; the worker reports Failed and deregisters (FR-021, FR-028). |
| CT-04 | md-bench | Rust CLI (reqwest, tokio); Python notebooks only for plots | Workload generation, Closed/open-loop load, TTFT/ITL/E2E measurement, GPU sampling, Result export | crates/md-bench/src/main.rs (planned) | Workload spec (TOML) | results/*.json, results/*.csv | HTTP/1.1 + SSE (as a client of IF-001) | Run on demand, same host or another host. | Records failed requests with their error code; never retries silently. |
<!-- /GENERATED:containers -->

## 4. Component architecture

<!-- GENERATED:layer:L3 -->
_Every component, grouped by the process it runs in._

```mermaid
flowchart LR
  subgraph G0["External"]
    X_CLIENT(["X-CLIENT<br/>Client"])
    C_19["C-19<br/>BenchClient"]
  end
  subgraph G1["md-frontend"]
    C_01["C-01<br/>Gateway"]
    C_02["C-02<br/>RequestValidator"]
    C_03["C-03<br/>Preprocessor"]
    C_04["C-04<br/>RequestManager"]
    C_05["C-05<br/>Router"]
    C_06["C-06<br/>WorkerRegistry"]
    C_07["C-07<br/>KvIndexer"]
    C_08["C-08<br/>PrefillRouter"]
    C_09["C-09<br/>ControlServer"]
    C_10["C-10<br/>RequestPlaneClient"]
  end
  subgraph G2["md-worker"]
    C_11["C-11<br/>WorkerServer"]
    C_12["C-12<br/>AdmissionScheduler"]
    C_13["C-13<br/>EngineAdapter"]
    C_14["C-14<br/>MockEngine"]
    C_15["C-15<br/>WorkerAgent"]
    C_16["C-16<br/>KvTransferService"]
  end
  subgraph G3["md-engine-vllm / GPU"]
    C_17["C-17<br/>VllmSidecar"]
    X_GPU(["X-GPU<br/>GPU"])
    X_MODEL(["X-MODEL<br/>Model Storage"])
  end
  subgraph G4["Shared libraries"]
    C_18["C-18<br/>Metrics"]
    C_20["C-20<br/>WireProtocol"]
    C_21["C-21<br/>Config"]
    X_PROM(["X-PROM<br/>Prometheus"])
  end
  X_CLIENT -->|IF-001| C_01
  X_CLIENT -->|IF-002| C_01
  C_01 -->|IF-003| C_02
  C_01 -->|IF-004| C_03
  C_01 -->|IF-005| C_04
  C_04 -->|IF-006| C_05
  C_05 -->|IF-007| C_06
  C_05 -->|IF-008| C_07
  C_04 -->|IF-009| C_10
  C_10 -->|IF-010| C_11
  C_11 -->|IF-011| C_12
  C_12 -->|IF-012| C_13
  C_13 -->|IF-013| C_17
  C_17 -->|IF-014| X_GPU
  C_15 -->|IF-016| C_09
  C_09 -->|IF-017| C_06
  C_13 -.->|IF-018| C_15
  C_15 -.->|IF-019| C_09
  C_09 -.->|IF-020| C_07
  C_06 -.->|IF-021| C_07
  C_17 -.->|IF-022| C_13
  C_04 -->|IF-023| C_08
  C_08 -->|IF-024| C_05
  C_08 -->|IF-025| C_10
  C_16 ==>|IF-026| C_16
  C_14 -->|IF-027| C_16
  C_04 -->|IF-028| C_18
  X_PROM -->|IF-029| C_18
  C_19 -->|IF-030| C_01
  C_15 -->|IF-031| C_21
  C_06 -.->|IF-032| C_04
  C_15 -->|IF-034| C_12
  C_15 -->|IF-035| C_13
  C_03 ==>|IF-036| X_MODEL
  C_17 ==>|IF-037| X_MODEL
```
<!-- /GENERATED:layer:L3 -->

Full specifications: [04-component-catalog.md](04-component-catalog.md). Two rules hold everywhere:

1. **One writer per entity** (see the ownership matrix in [07-traceability-matrix.md](07-traceability-matrix.md#7-data-ownership-matrix)). The RequestManager is the only writer of RequestRecord; the WorkerRegistry the only writer of WorkerRecord; the KvIndexer the only writer of the prefix index.
2. **Select, then dispatch.** The Router chooses and books; the RequestManager dispatches and owns the outcome.

## 5. Process and thread architecture

<!-- GENERATED:layer:L4 -->
_Process boundaries (solid groups) and what crosses them. Inside md-frontend and md-worker everything is tokio tasks on one multi-threaded runtime; only tokenization may use spawn_blocking._

```mermaid
flowchart LR
  subgraph G0["Process: md-frontend (1 tokio runtime)"]
    C_01["C-01<br/>Gateway"]
    C_04["C-04<br/>RequestManager"]
    C_05["C-05<br/>Router"]
    C_07["C-07<br/>KvIndexer"]
    C_09["C-09<br/>ControlServer"]
    C_10["C-10<br/>RequestPlaneClient"]
  end
  subgraph G1["Process: md-worker #i"]
    C_11["C-11<br/>WorkerServer"]
    C_12["C-12<br/>AdmissionScheduler"]
    C_13["C-13<br/>EngineAdapter"]
    C_15["C-15<br/>WorkerAgent"]
    C_16["C-16<br/>KvTransferService"]
  end
  subgraph G2["Process: md-engine-vllm #i (Python asyncio)"]
    C_17["C-17<br/>VllmSidecar"]
  end
  C_01 -->|IF-005| C_04
  C_04 -->|IF-006| C_05
  C_05 -->|IF-008| C_07
  C_04 -->|IF-009| C_10
  C_10 -->|IF-010| C_11
  C_11 -->|IF-011| C_12
  C_12 -->|IF-012| C_13
  C_13 -->|IF-013| C_17
  C_15 -->|IF-016| C_09
  C_15 -.->|IF-019| C_09
  C_09 -.->|IF-020| C_07
  C_17 -.->|IF-022| C_13
  C_16 ==>|IF-026| C_16
  C_15 -->|IF-034| C_12
```
<!-- /GENERATED:layer:L4 -->

| Component | Process | Execution model | Communicates with | Mechanism |
|---|---|---|---|---|
| Gateway (C-01) | md-frontend | one tokio task per HTTP connection (axum) | RequestManager | in-process async call + mpsc stream (IF-005) |
| Validator, Preprocessor (C-02, C-03) | md-frontend | sync functions on the caller's task; tokenization moves to `spawn_blocking` only if measured > ~100 us | Gateway | direct call |
| RequestManager (C-04) | md-frontend | one task per in-flight request; `select!` over stream, cancel token, deadline | Router, RequestPlaneClient, PrefillRouter | direct call / async call |
| Router (C-05) | md-frontend | sync, on the request's task | Registry (shared read), KvIndexer (actor query) | `RwLock` snapshot / mpsc+oneshot |
| WorkerRegistry (C-06) | md-frontend | shared state + one lease-sweeper task | ControlServer, Router, RequestManager, KvIndexer | `RwLock`, broadcast, mpsc |
| KvIndexer (C-07) | md-frontend | single actor task owning the trie | ControlServer, Router | bounded mpsc inbox |
| ControlServer (C-09) | md-frontend | one task per worker connection | WorkerAgent (remote) | **TCP** (IF-016, IF-019) |
| RequestPlaneClient (C-10) | md-frontend | runs on the request task; one TCP connection per attempt | WorkerServer (remote) | **TCP** (IF-010) |
| WorkerServer (C-11) | md-worker | one task per request connection | AdmissionScheduler | async call + mpsc |
| AdmissionScheduler (C-12) | md-worker | one dispatcher task + queue | Engine | trait call (IF-012) |
| MockEngine (C-14) | md-worker | one step-loop task (the "GPU") | KvTransferService | in-process |
| RemoteVllmEngine (C-13) | md-worker | one task per request + one KV-event task | VllmSidecar (other process) | **HTTP over loopback** (IF-013, IF-022) |
| WorkerAgent (C-15) | md-worker | control-loop task + heartbeat timer + signal task | ControlServer (remote) | **TCP** |
| KvTransferService (C-16) | md-worker | server task + per-pull tasks | other worker | **TCP** (IF-026) |
| VllmSidecar (C-17) | md-engine-vllm | Python asyncio; vLLM AsyncLLM runs its engine core in its own process | GPU | CUDA via vLLM |

**Why each process boundary exists**

- *frontend | worker*: workers fail independently, scale independently, and in production run on other hosts. It is the boundary where request ownership must be explicit.
- *worker | sidecar*: vLLM is a Python library; isolating it keeps Rust in charge of protocol and lifecycle and lets the worker survive or report an engine crash.
- *worker | worker (KV transfer)*: prefill and decode pools are separate processes by definition.

There is no process boundary inside the frontend: splitting Router or Registry into services would add RPC with no learning value and create a consistency problem (stale load) that Dynamo solves with bookings in one process.

## 6. Request lifecycle

The request state machine (generated from SM-REQ):

<!-- GENERATED:state:SM-REQ -->
```mermaid
stateDiagram-v2
  [*] --> Created
  Created --> Queued: admitted
  Created --> Failed: admission rejected
  Queued --> Prefilling: disagg path chosen
  Queued --> Dispatched: routed + request sent
  Prefilling --> Dispatched: KvHandle received or local fallback; decode sent
  Dispatched --> Streaming: first token
  Dispatched --> Retrying: retryable error before first token
  Streaming --> Retrying: worker failure and migration_limit > 0
  Retrying --> Dispatched: re-routed
  Streaming --> Completed: Done
  Dispatched --> Completed: Done with zero tokens
  Created --> Cancelled: client disconnect
  Queued --> Cancelled: client disconnect
  Prefilling --> Cancelled: client disconnect
  Dispatched --> Cancelled: client disconnect
  Streaming --> Cancelled: client disconnect
  Retrying --> Cancelled: client disconnect
  Created --> TimedOut: deadline
  Queued --> TimedOut: deadline
  Prefilling --> TimedOut: deadline
  Dispatched --> TimedOut: deadline
  Streaming --> TimedOut: deadline
  Retrying --> TimedOut: deadline
  Created --> Failed: non-retryable error or retries exhausted
  Queued --> Failed: non-retryable error or retries exhausted
  Prefilling --> Failed: non-retryable error or retries exhausted
  Dispatched --> Failed: non-retryable error or retries exhausted
  Streaming --> Failed: non-retryable error or retries exhausted
  Retrying --> Failed: non-retryable error or retries exhausted
  Completed --> [*]
  Failed --> [*]
  Cancelled --> [*]
  TimedOut --> [*]
```
<!-- /GENERATED:state:SM-REQ -->

Who owns the request at each point: the **Gateway** until `submit` returns; the **RequestManager** from then until a terminal state, including while it is on a worker (the worker owns only the *attempt*); a **worker** never decides that a request has failed, it only reports an attempt's outcome.

### 6.1 Normal inference request (WF-01)

<!-- GENERATED:sequence:WF-01 -->
Requirements: FR-001, FR-002, FR-005, FR-008, FR-011

```mermaid
sequenceDiagram
  %% WF-01 Normal (non-streaming) inference request
  participant X_CLIENT as Client
  participant C_01 as Gateway
  participant C_02 as RequestValidator
  participant C_03 as Preprocessor
  participant C_04 as RequestManager
  participant C_05 as Router
  participant C_06 as WorkerRegistry
  participant C_10 as RequestPlaneClient
  participant C_11 as WorkerServer
  participant C_12 as AdmissionScheduler
  participant C_13 as EngineAdapter
  participant C_14 as MockEngine
  X_CLIENT->>C_01: IF-001: DM-01
  C_01->>C_02: IF-003: DM-01
  C_01->>C_03: IF-004: ValidRequest -> DM-02
  C_01-)C_04: IF-005: DM-02
  Note over C_04: Created -> Queued
  C_04->>C_05: IF-006: RouteQuery -> DM-09
  Note over C_05: Queued
  C_05->>C_06: IF-007: snapshot
  C_04-)C_10: IF-009: DM-10
  Note over C_10: Queued -> Dispatched
  C_10-)C_11: IF-010: Frame generate
  C_11-)C_12: IF-011: DM-12
  Note over C_12: worker: queued
  C_12-)C_13: IF-012: EngineRequest
  Note over C_13: worker: running
  C_13-)C_14: IF-012: EngineRequest (mock impl)
  Note over C_14: prefill then decode steps
  C_11-)C_10: IF-010: Frame token*, done
  Note over C_10: Dispatched -> Streaming -> Completed
  C_04-)C_01: IF-005: ClientEvent::Finished
  Note over C_01: Completed
  C_01->>X_CLIENT: IF-001: JSON completion
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | Client | Gateway | IF-001 | DM-01 | - | sync | Malformed -> 400 |
| 2 | Gateway | RequestValidator | IF-003 | DM-01 | - | sync | Invalid -> 400 |
| 3 | Gateway | Preprocessor | IF-004 | ValidRequest -> DM-02 | - | sync | Too long -> 400 |
| 4 | Gateway | RequestManager | IF-005 | DM-02 | Created -> Queued | async | Overloaded -> 429 |
| 5 | RequestManager | Router | IF-006 | RouteQuery -> DM-09 | Queued | sync | NoWorkers -> 503 |
| 6 | Router | WorkerRegistry | IF-007 | snapshot | - | sync | - |
| 7 | RequestManager | RequestPlaneClient | IF-009 | DM-10 | Queued -> Dispatched | async | CannotConnect -> retry |
| 8 | RequestPlaneClient | WorkerServer | IF-010 | Frame generate | - | async | Disconnected -> retry |
| 9 | WorkerServer | AdmissionScheduler | IF-011 | DM-12 | worker: queued | async | Overloaded -> Error frame |
| 10 | AdmissionScheduler | EngineAdapter | IF-012 | EngineRequest | worker: running | async | engine_error |
| 11 | EngineAdapter | MockEngine | IF-012 | EngineRequest (mock impl) | prefill then decode steps | async | oom |
| 12 | WorkerServer | RequestPlaneClient | IF-010 | Frame token*, done | Dispatched -> Streaming -> Completed | async | StreamIncomplete |
| 13 | RequestManager | Gateway | IF-005 | ClientEvent::Finished | Completed | async | - |
| 14 | Gateway | Client | IF-001 | JSON completion | - | sync | - |
<!-- /GENERATED:sequence:WF-01 -->

### 6.2 Streaming inference request (WF-02)

<!-- GENERATED:sequence:WF-02 -->
Requirements: FR-004, FR-027

```mermaid
sequenceDiagram
  %% WF-02 Streaming inference request
  participant X_CLIENT as Client
  participant C_01 as Gateway
  participant C_04 as RequestManager
  participant C_10 as RequestPlaneClient
  participant C_11 as WorkerServer
  X_CLIENT->>C_01: IF-001: DM-01 stream=true
  C_01-)C_04: IF-005: DM-02
  Note over C_04: Created -> Queued
  C_04-)C_10: IF-009: DM-10
  Note over C_10: Dispatched
  C_10-)C_11: IF-010: generate
  C_11-)C_10: IF-010: token index 0
  Note over C_10: Streaming
  C_04-)C_01: IF-005: ClientEvent::Token
  Note over C_01: Streaming
  C_01-)X_CLIENT: IF-001: SSE data: {...}
  Note over X_CLIENT: TTFT observed
  C_11-)C_10: IF-010: token 1..n-1, done
  Note over C_10: Completed
  C_01-)X_CLIENT: IF-001: final event + [DONE]
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | Client | Gateway | IF-001 | DM-01 stream=true | - | sync | - |
| 2 | Gateway | RequestManager | IF-005 | DM-02 | Created -> Queued | async | 429/503 as HTTP status (headers not sent yet) |
| 3 | RequestManager | RequestPlaneClient | IF-009 | DM-10 | Dispatched | async | - |
| 4 | RequestPlaneClient | WorkerServer | IF-010 | generate | - | async | - |
| 5 | WorkerServer | RequestPlaneClient | IF-010 | token index 0 | Streaming | async | - |
| 6 | RequestManager | Gateway | IF-005 | ClientEvent::Token | Streaming | async | - |
| 7 | Gateway | Client | IF-001 | SSE data: {...} | TTFT observed | async | client gone -> WF-03 |
| 8 | WorkerServer | RequestPlaneClient | IF-010 | token 1..n-1, done | Completed | async | - |
| 9 | Gateway | Client | IF-001 | final event + [DONE] | - | async | - |
<!-- /GENERATED:sequence:WF-02 -->

### 6.3 Request cancellation (WF-03)

<!-- GENERATED:sequence:WF-03 -->
Requirements: FR-010, FR-029, FR-037

```mermaid
sequenceDiagram
  %% WF-03 Request cancellation (client disconnect)
  participant X_CLIENT as Client
  participant C_01 as Gateway
  participant C_04 as RequestManager
  participant C_10 as RequestPlaneClient
  participant C_11 as WorkerServer
  participant C_12 as AdmissionScheduler
  participant C_13 as EngineAdapter
  participant C_18 as Metrics
  X_CLIENT-)C_01: IF-001: TCP close
  C_01-)C_04: IF-005: CancellationToken::cancel()
  Note over C_04: Streaming -> Cancelled
  C_04-)C_10: IF-009: cancel attempt token
  C_10-)C_11: IF-010: Frame cancel, then close
  C_11-)C_12: IF-011: item token cancelled
  Note over C_12: queued item dropped OR running
  C_12-)C_13: IF-012: cancel token
  Note over C_13: engine abort, blocks freed
  C_04->>C_18: IF-028: cancelled_total++ , timing record
  Note over C_18: Cancelled (terminal)
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | Client | Gateway | IF-001 | TCP close | - | async | - |
| 2 | Gateway | RequestManager | IF-005 | CancellationToken::cancel() | Streaming -> Cancelled | async | - |
| 3 | RequestManager | RequestPlaneClient | IF-009 | cancel attempt token | - | async | - |
| 4 | RequestPlaneClient | WorkerServer | IF-010 | Frame cancel, then close | - | async | If write fails, close alone is the signal |
| 5 | WorkerServer | AdmissionScheduler | IF-011 | item token cancelled | queued item dropped OR running | async | - |
| 6 | AdmissionScheduler | EngineAdapter | IF-012 | cancel token | engine abort; blocks freed | async | - |
| 7 | RequestManager | Metrics | IF-028 | cancelled_total++ , timing record | Cancelled (terminal) | sync | - |
<!-- /GENERATED:sequence:WF-03 -->

### 6.4 Worker failure (WF-04)

<!-- GENERATED:sequence:WF-04 -->
Requirements: FR-012, FR-018, FR-023

```mermaid
sequenceDiagram
  %% WF-04 Worker failure during a request
  participant C_11 as WorkerServer
  participant C_10 as RequestPlaneClient
  participant C_04 as RequestManager
  participant C_09 as ControlServer
  participant C_06 as WorkerRegistry
  participant C_05 as Router
  participant C_07 as KvIndexer
  C_11-)C_10: IF-010: socket reset (worker crashed)
  Note over C_10: Streaming
  C_10-)C_04: IF-009: TransportError::StreamIncomplete
  Note over C_04: Streaming -> Retrying (if migration) | Failed
  C_09->>C_06: IF-017: ConnectionLost(worker)
  Note over C_06: worker Ready -> Unavailable
  C_04->>C_05: IF-006: RouteQuery{exclude:[failed]}
  Note over C_05: Retrying
  C_04-)C_10: IF-009: DM-10 attempt=2, prompt+generated tokens
  Note over C_10: Retrying -> Dispatched
  C_10-)C_11: IF-010: generate on worker B
  Note over C_11: Dispatched -> Streaming -> Completed
  C_06-)C_04: IF-032: WorkerEvent::Removed
  C_06-)C_07: IF-021: remove_worker
  Note over C_07: index entries dropped
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | WorkerServer | RequestPlaneClient | IF-010 | socket reset (worker crashed) | Streaming | async | - |
| 2 | RequestPlaneClient | RequestManager | IF-009 | TransportError::StreamIncomplete | Streaming -> Retrying (if migration) \| Failed | async | - |
| 3 | ControlServer | WorkerRegistry | IF-017 | ConnectionLost(worker) | worker Ready -> Unavailable | sync | - |
| 4 | RequestManager | Router | IF-006 | RouteQuery{exclude:[failed]} | Retrying | sync | NoWorkers -> Failed |
| 5 | RequestManager | RequestPlaneClient | IF-009 | DM-10 attempt=2, prompt+generated tokens | Retrying -> Dispatched | async | - |
| 6 | RequestPlaneClient | WorkerServer | IF-010 | generate on worker B | Dispatched -> Streaming -> Completed | async | - |
| 7 | WorkerRegistry | RequestManager | IF-032 | WorkerEvent::Removed | - | event | - |
| 8 | WorkerRegistry | KvIndexer | IF-021 | remove_worker | index entries dropped | event | - |
<!-- /GENERATED:sequence:WF-04 -->

### 6.5 Request timeout (WF-05)

<!-- GENERATED:sequence:WF-05 -->
Requirements: FR-009

```mermaid
sequenceDiagram
  %% WF-05 Request timeout
  participant C_04 as RequestManager
  participant C_10 as RequestPlaneClient
  participant C_11 as WorkerServer
  participant C_01 as Gateway
  participant X_CLIENT as Client
  C_04-)C_04: IF-005: deadline sleep fires in select!
  Note over C_04: Dispatched|Streaming -> TimedOut
  C_04-)C_10: IF-009: cancel attempt
  C_10-)C_11: IF-010: Frame cancel
  Note over C_11: worker aborts
  C_04-)C_01: IF-005: ClientEvent::Failed(deadline_exceeded)
  Note over C_01: TimedOut
  C_01->>X_CLIENT: IF-001: 504 or SSE error event
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | RequestManager | RequestManager | IF-005 | deadline sleep fires in select! | Dispatched\|Streaming -> TimedOut | async | - |
| 2 | RequestManager | RequestPlaneClient | IF-009 | cancel attempt | - | async | - |
| 3 | RequestPlaneClient | WorkerServer | IF-010 | Frame cancel | worker aborts | async | - |
| 4 | RequestManager | Gateway | IF-005 | ClientEvent::Failed(deadline_exceeded) | TimedOut | async | - |
| 5 | Gateway | Client | IF-001 | 504 or SSE error event | - | sync | - |
<!-- /GENERATED:sequence:WF-05 -->

### 6.6 Worker registration (WF-06)

<!-- GENERATED:sequence:WF-06 -->
Requirements: FR-019, FR-021, FR-020

```mermaid
sequenceDiagram
  %% WF-06 Worker registration
  participant C_15 as WorkerAgent
  participant C_21 as Config
  participant C_13 as EngineAdapter
  participant C_09 as ControlServer
  participant C_06 as WorkerRegistry
  participant C_12 as AdmissionScheduler
  C_15->>C_21: IF-031: config
  Note over C_21: Starting
  C_15-)C_13: IF-035: health_probe
  Note over C_13: Starting
  C_15-)C_09: IF-016: Frame register (DM-05)
  Note over C_09: Registering
  C_09->>C_06: IF-017: RegistryEvent::Register
  Note over C_06: frontend: Ready
  C_09-)C_15: IF-016: Frame register_ack{lease_ttl_ms, heartbeat_ms}
  Note over C_15: worker: Ready
  C_15->>C_12: IF-034: load()
  C_15-)C_09: IF-016: Frame heartbeat (DM-08) every 1 s
  Note over C_09: lease renewed
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | WorkerAgent | Config | IF-031 | config | Starting | sync | invalid -> exit 2 |
| 2 | WorkerAgent | EngineAdapter | IF-035 | health_probe | Starting | async | 3 failures -> Failed |
| 3 | WorkerAgent | ControlServer | IF-016 | Frame register (DM-05) | Registering | control | frontend down -> backoff |
| 4 | ControlServer | WorkerRegistry | IF-017 | RegistryEvent::Register | frontend: Ready | sync | Duplicate -> reject |
| 5 | ControlServer | WorkerAgent | IF-016 | Frame register_ack{lease_ttl_ms, heartbeat_ms} | worker: Ready | control | - |
| 6 | WorkerAgent | AdmissionScheduler | IF-034 | load() | - | sync | - |
| 7 | WorkerAgent | ControlServer | IF-016 | Frame heartbeat (DM-08) every 1 s | lease renewed | control | missed -> RULE-012 |
<!-- /GENERATED:sequence:WF-06 -->

### 6.7 Worker shutdown (WF-07)

<!-- GENERATED:sequence:WF-07 -->
Requirements: FR-022

```mermaid
sequenceDiagram
  %% WF-07 Worker graceful shutdown
  participant C_15 as WorkerAgent
  participant C_09 as ControlServer
  participant C_06 as WorkerRegistry
  participant C_12 as AdmissionScheduler
  participant C_13 as EngineAdapter
  C_15-)C_09: IF-016: Frame draining
  Note over C_09: Ready -> Draining
  C_09->>C_06: IF-017: RegistryEvent::Draining
  Note over C_06: not routable
  C_15->>C_12: IF-034: drain()
  Note over C_12: admission closed
  C_12-)C_13: IF-012: in-flight finish normally
  C_15-)C_09: IF-016: Frame deregister
  Note over C_09: Draining -> Stopped
  C_09->>C_06: IF-017: RegistryEvent::Deregister
  Note over C_06: removed
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | WorkerAgent | ControlServer | IF-016 | Frame draining | Ready -> Draining | control | - |
| 2 | ControlServer | WorkerRegistry | IF-017 | RegistryEvent::Draining | not routable | sync | - |
| 3 | WorkerAgent | AdmissionScheduler | IF-034 | drain() | admission closed | sync | - |
| 4 | AdmissionScheduler | EngineAdapter | IF-012 | in-flight finish normally | - | async | grace elapsed -> cancel with worker_unavailable (retryable) |
| 5 | WorkerAgent | ControlServer | IF-016 | Frame deregister | Draining -> Stopped | control | - |
| 6 | ControlServer | WorkerRegistry | IF-017 | RegistryEvent::Deregister | removed | sync | - |
<!-- /GENERATED:sequence:WF-07 -->

### 6.8 KV-aware routing (WF-08)

<!-- GENERATED:sequence:WF-08 -->
Requirements: FR-016, FR-030, FR-031, FR-032

```mermaid
sequenceDiagram
  %% WF-08 KV-aware routing
  participant C_14 as MockEngine
  participant C_13 as EngineAdapter
  participant C_15 as WorkerAgent
  participant C_09 as ControlServer
  participant C_07 as KvIndexer
  participant C_01 as Gateway
  participant C_03 as Preprocessor
  participant C_04 as RequestManager
  participant C_05 as Router
  participant C_06 as WorkerRegistry
  participant C_10 as RequestPlaneClient
  C_14-)C_13: IF-012: blocks committed during an earlier request
  Note over C_13: Active -> Cached
  C_13-)C_15: IF-018: KvEvent Stored
  C_15-)C_09: IF-019: Frame kv_events (batched)
  C_09-)C_07: IF-020: RouterEvent
  Note over C_07: index updated
  C_01->>C_03: IF-004: new prompt -> block_hashes
  C_04->>C_05: IF-006: RouteQuery{block_hashes}
  Note over C_05: Queued
  C_05-)C_07: IF-008: find_matches -> DM-15
  C_05->>C_06: IF-007: loads
  Note over C_06: cost computed per worker
  C_04-)C_10: IF-009: dispatch to cache-hot worker
  Note over C_10: Dispatched
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | MockEngine | EngineAdapter | IF-012 | blocks committed during an earlier request | Active -> Cached | async | - |
| 2 | EngineAdapter | WorkerAgent | IF-018 | KvEvent Stored | - | event | channel full -> gap |
| 3 | WorkerAgent | ControlServer | IF-019 | Frame kv_events (batched) | - | event | - |
| 4 | ControlServer | KvIndexer | IF-020 | RouterEvent | index updated | event | - |
| 5 | Gateway | Preprocessor | IF-004 | new prompt -> block_hashes | - | sync | - |
| 6 | RequestManager | Router | IF-006 | RouteQuery{block_hashes} | Queued | sync | - |
| 7 | Router | KvIndexer | IF-008 | find_matches -> DM-15 | - | async | timeout -> overlap 0 |
| 8 | Router | WorkerRegistry | IF-007 | loads | cost computed per worker | sync | - |
| 9 | RequestManager | RequestPlaneClient | IF-009 | dispatch to cache-hot worker | Dispatched | async | - |
<!-- /GENERATED:sequence:WF-08 -->

The `t_ms` values in workflows.json are illustrative orders of magnitude for a mock run on loopback, used by the explorer's timeline; they are not measurements.

## 7. Prefill and decode architecture

<!-- GENERATED:layer:L7 -->
_Disaggregated path (M11). The worker group represents two instances: one with role=prefill, one with role=decode. IF-026 connects them._

```mermaid
flowchart LR
  subgraph G0["Frontend"]
    C_04["C-04<br/>RequestManager"]
    C_08["C-08<br/>PrefillRouter"]
    C_05["C-05<br/>Router"]
    C_07["C-07<br/>KvIndexer"]
    C_10["C-10<br/>RequestPlaneClient"]
  end
  subgraph G1["Workers (prefill + decode instances)"]
    C_11["C-11<br/>WorkerServer"]
    C_12["C-12<br/>AdmissionScheduler"]
    C_14["C-14<br/>MockEngine"]
    C_16["C-16<br/>KvTransferService"]
  end
  C_04 -->|IF-006| C_05
  C_05 -->|IF-008| C_07
  C_04 -->|IF-009| C_10
  C_10 -->|IF-010| C_11
  C_11 -->|IF-011| C_12
  C_04 -->|IF-023| C_08
  C_08 -->|IF-024| C_05
  C_08 -->|IF-025| C_10
  C_16 ==>|IF-026| C_16
  C_14 -->|IF-027| C_16
```
<!-- /GENERATED:layer:L7 -->

<!-- GENERATED:sequence:WF-09 -->
Requirements: FR-040, FR-041, FR-042, FR-043

```mermaid
sequenceDiagram
  %% WF-09 Disaggregated prefill/decode request
  participant C_04 as RequestManager
  participant C_08 as PrefillRouter
  participant C_05 as Router
  participant C_10 as RequestPlaneClient
  participant C_11 as WorkerServer
  participant C_14 as MockEngine
  participant C_16 as KvTransferService
  C_04-)C_08: IF-023: DM-02
  Note over C_08: Queued -> Prefilling
  C_08->>C_05: IF-024: RouteQuery{role: prefill}
  C_08-)C_10: IF-025: GenerateRequest{phase: prefill, max_tokens: 1}
  C_10-)C_11: IF-010: to prefill worker, Done carries KvHandle
  Note over C_11: prefill worker: blocks Staged
  C_04->>C_05: IF-006: RouteQuery{role: decode}
  Note over C_05: Prefilling -> Dispatched
  C_04-)C_10: IF-009: GenerateRequest{phase: decode, kv_handle}
  C_14-)C_16: IF-027: pull(handle)
  Note over C_16: decode worker
  C_16-)C_16: IF-026: Pull -> BlockData* -> PullDone -> Release
  Note over C_16: Pending -> Pulling -> Released
  C_11-)C_10: IF-010: tokens (first token from handle), done
  Note over C_10: Streaming -> Completed
```

| # | From | To | Interface | Data | State change | Mode | Failure |
|---|---|---|---|---|---|---|---|
| 1 | RequestManager | PrefillRouter | IF-023 | DM-02 | Queued -> Prefilling | async | - |
| 2 | PrefillRouter | Router | IF-024 | RouteQuery{role: prefill} | - | sync | NoWorkers -> Local |
| 3 | PrefillRouter | RequestPlaneClient | IF-025 | GenerateRequest{phase: prefill, max_tokens: 1} | - | async | - |
| 4 | RequestPlaneClient | WorkerServer | IF-010 | to prefill worker; Done carries KvHandle | prefill worker: blocks Staged | async | error -> Local |
| 5 | RequestManager | Router | IF-006 | RouteQuery{role: decode} | Prefilling -> Dispatched | sync | - |
| 6 | RequestManager | RequestPlaneClient | IF-009 | GenerateRequest{phase: decode, kv_handle} | - | async | - |
| 7 | MockEngine | KvTransferService | IF-027 | pull(handle) | decode worker | async | fail -> local prefill (FR-043) |
| 8 | KvTransferService | KvTransferService | IF-026 | Pull -> BlockData* -> PullDone -> Release | Pending -> Pulling -> Released | data | disconnect -> Failed; TTL frees |
| 9 | WorkerServer | RequestPlaneClient | IF-010 | tokens (first token from handle), done | Streaming -> Completed | async | - |
<!-- /GENERATED:sequence:WF-09 -->

| Request kind | What it is | Who runs it | KV result |
|---|---|---|---|
| Normal (aggregated) | prefill + decode on one worker | role=aggregated | KV stays on that worker (Cached after finish) |
| Prefill request | copy with `phase=prefill`, `max_tokens=1` | role=prefill | blocks **Staged** under a `transfer_id`; first token returned with the KvHandle |
| Decode request | `phase=decode` with `kv_handle`; prompt tokens still included so a fallback can prefill locally | role=decode | pulled blocks become Active on the decode worker |
| KV-transfer operation | IF-026 pull between workers, not a request | decode worker's KvTransferService pulls from prefill worker's | prefill blocks Released -> Cached |

**KV ownership during transfer:** the prefill worker owns the blocks until it receives `Release` (or the TTL fires, RULE-013). The decode worker owns its copy once `PullDone` arrives. The request is in state `Prefilling` until the decode request is dispatched; during the pull it is `Dispatched` (from the frontend's view, the decode worker is just slow to produce its first token).

**Transfer failure:** decode falls back to local prefill (FR-043) and the request completes with higher TTFT; staged blocks are reclaimed by TTL. This is not "two endpoints": the handle, staging, TTL and fallback are what make it disaggregation.

## 8. GPU architecture (provisional)

<!-- GENERATED:layer:L8 -->
_PROVISIONAL (A-02): one md-worker + one md-engine-vllm per GPU, pinned with CUDA_VISIBLE_DEVICES=i. Tensor parallelism, if ever used, stays inside vLLM. Replace with real topology after OQ-01._

```mermaid
flowchart LR
  subgraph G0["md-worker #i"]
    C_15["C-15<br/>WorkerAgent"]
    C_13["C-13<br/>EngineAdapter"]
  end
  subgraph G1["md-engine-vllm #i"]
    C_17["C-17<br/>VllmSidecar"]
  end
  subgraph G2["Hardware"]
    X_GPU(["X-GPU<br/>GPU"])
    X_MODEL(["X-MODEL<br/>Model Storage"])
  end
  subgraph G3["Monitoring"]
    C_19["C-19<br/>BenchClient"]
  end
  C_19 -- "FR-051 NVML sampling" --> X_GPU
  C_13 -->|IF-013| C_17
  C_17 -->|IF-014| X_GPU
  C_17 -.->|IF-022| C_13
  C_15 -->|IF-035| C_13
  C_17 ==>|IF-037| X_MODEL
```
<!-- /GENERATED:layer:L8 -->

| Concern | v1 design |
|---|---|
| GPU ownership | Each GPU is owned by exactly one md-engine-vllm process (`CUDA_VISIBLE_DEVICES=i`). Nothing else touches it. |
| Model placement | Full model replica per GPU (data parallel). Model must fit one GPU with KV headroom (`gpu_memory_utilization` ~0.85). |
| Worker-to-GPU mapping | md-worker #i <-> md-engine-vllm #i <-> GPU i, ports derived from i. Registration carries `gpu {index, name, memory_mib}`. |
| GPU memory | Weights + vLLM KV pool + activations, managed by vLLM. Mini Dynamo reads KV capacity (blocks) from the sidecar at startup and reports usage via KV events and LoadReport. |
| Tensor parallelism | Not orchestrated (LIM-H01). If ever used, `tensor_parallel_size` is a sidecar flag and one worker owns several GPUs. |
| Synchronization / communication | Inside vLLM only (CUDA streams, NCCL for TP). Cross-GPU KV transfer: simulated over TCP in mock mode (LIM-T03). |
| Monitoring | md-bench samples NVML every 200 ms (FR-051); sidecar exposes vLLM's own metrics. |

Replace this section with the real topology once `nvidia-smi topo -m` is available (OQ-01). Example for a 2-GPU PCIe box:

```text
Host
├── md-frontend            :8000 (HTTP)  :7000 (control)
├── md-worker 0  :9000 ─── md-engine-vllm 0 :8100 ── GPU0 (CUDA_VISIBLE_DEVICES=0)
└── md-worker 1  :9001 ─── md-engine-vllm 1 :8101 ── GPU1 (CUDA_VISIBLE_DEVICES=1)
     GPU0 <── PCIe ──> GPU1   (no NVLink assumed)
```

## 9. Deployment architecture

<!-- GENERATED:layer:L10 -->
_v1 deployment: one host. docker-compose for mock mode; bare processes or compose with GPU reservation for vllm mode._

```mermaid
flowchart LR
  subgraph G0["Host A (GPU server)"]
    CT_01["CT-01<br/>md-frontend"]
    CT_02["CT-02<br/>md-worker"]
    CT_03["CT-03<br/>md-engine-vllm"]
    X_GPU(["X-GPU<br/>GPU"])
  end
  subgraph G1["Anywhere"]
    CT_04["CT-04<br/>md-bench"]
    X_PROM(["X-PROM<br/>Prometheus"])
  end
  CT_04 -- ":8000" --> CT_01
  CT_01 -- "127.0.0.1:9000+i" --> CT_02
  CT_02 -- "127.0.0.1:7000" --> CT_01
  CT_02 -- "127.0.0.1:8100+i" --> CT_03
  CT_03 -- "CUDA_VISIBLE_DEVICES=i" --> X_GPU
  X_PROM -- ":8000/metrics" --> CT_01
  X_PROM -- ":9100+i/metrics" --> CT_02
```
<!-- /GENERATED:layer:L10 -->

- **Mock mode:** `docker compose up` (frontend + 4 mock workers + Prometheus), or `cargo run` each binary. No GPU.
- **GPU mode:** one frontend, one worker + sidecar per GPU, launched by a script that sets `CUDA_VISIBLE_DEVICES` and ports.
- **Configuration:** `config/frontend.toml`, `config/worker.toml`, overridable with `MD_*` environment variables (C-21).

## 10. Observability architecture

<!-- GENERATED:layer:L11 -->
_Metrics, logs and timing records._

```mermaid
flowchart LR
  subgraph G0["Producers"]
    C_01["C-01<br/>Gateway"]
    C_04["C-04<br/>RequestManager"]
    C_05["C-05<br/>Router"]
    C_11["C-11<br/>WorkerServer"]
    C_12["C-12<br/>AdmissionScheduler"]
    C_14["C-14<br/>MockEngine"]
    C_15["C-15<br/>WorkerAgent"]
  end
  subgraph G1["Collection"]
    C_18["C-18<br/>Metrics"]
    X_PROM(["X-PROM<br/>Prometheus"])
  end
  subgraph G2["Client-side"]
    C_19["C-19<br/>BenchClient"]
  end
  C_04 -->|IF-028| C_18
  X_PROM -->|IF-029| C_18
  C_19 -->|IF-030| C_01
```
<!-- /GENERATED:layer:L11 -->

### Metric catalog

Names are the contract checked by TS-046. Labels are bounded (NFR-017).

| Metric | Type | Labels | Emitted by |
|---|---|---|---|
| `md_frontend_requests_total` | counter | `code` | C-04 |
| `md_frontend_inflight` | gauge | - | C-04 |
| `md_frontend_ttft_seconds` | histogram | `policy` | C-04 |
| `md_frontend_itl_seconds` | histogram | `policy` | C-04 |
| `md_frontend_e2e_seconds` | histogram | `policy` | C-04 |
| `md_frontend_route_seconds` | histogram | `policy` | C-05 |
| `md_frontend_route_overlap_blocks` | histogram | - | C-05 |
| `md_frontend_retries_total` | counter | `reason` | C-04 |
| `md_frontend_cancellations_total` | counter | `stage` | C-04 |
| `md_frontend_workers` | gauge | `state`, `role` | C-06 |
| `md_frontend_kv_events_total` | counter | `kind` | C-07 |
| `md_worker_queue_depth` | gauge | `worker_id` | C-12 |
| `md_worker_queue_wait_seconds` | histogram | `worker_id` | C-12 |
| `md_worker_inflight` | gauge | `worker_id` | C-12 |
| `md_worker_rejections_total` | counter | `worker_id`, `code` | C-12 |
| `md_worker_kv_blocks` | gauge | `worker_id`, `state` | C-14 |
| `md_worker_prefix_hit_ratio` | histogram | `worker_id` | C-14 |
| `md_worker_kv_transfer_seconds` / `_bytes` | histogram | `worker_id` | C-16 |
| `md_worker_engine_step_seconds` | histogram | `worker_id` | C-14 |

### Logs and timing records

JSON lines via `tracing`; every request-scoped event has `request_id`, worker events add `worker_id` and `attempt`. At a terminal state the RequestManager logs one `request.timing` event (DM-17); `jq` over these lines is the primary analysis input next to md-bench output. OpenTelemetry tracing is EXT-11.

### Experiments

<!-- GENERATED:experiments -->
| ID | Experiment | Question | Setup | Metrics | Milestone |
|---|---|---|---|---|---|
| EXP-01 | Single-worker baseline | What TTFT/ITL/throughput does one worker give vs concurrency? | 1 worker; concurrency 1,2,4,...,64; ISL 512, OSL 128 | TTFT p50/p99, ITL p50, output tok/s, GPU util | M9 |
| EXP-02 | Orchestration overhead | How much latency does Mini Dynamo add over calling the engine directly? | Same workload against sidecar and through frontend | delta TTFT, delta ITL | M9 |
| EXP-03 | Mock calibration | Do mock step-time coefficients reproduce real vLLM curves? | Fit a,b,c from EXP-01; re-run in mock | error % per point | M9 |
| EXP-04 | Scaling with workers | Does throughput scale 1->8 workers? | mock, open loop increasing rate | max sustainable rate at p99 TTFT SLO | M7 |
| EXP-05 | Frontend concurrency ceiling | How many concurrent streams before the frontend is the bottleneck? | mock with zero-cost engine | CPU %, req/s, errors | M7 |
| EXP-06 | KV-aware vs round-robin vs least-loaded | When does KV-aware routing reduce TTFT? | Shared-prefix workload: P prefixes x L tokens; vary P and prefix ratio | cache hit rate, TTFT p50/p99, load imbalance | M10 |
| EXP-07 | Disaggregated vs aggregated | When does P/D disaggregation improve ITL / goodput, and what does KV transfer cost? | mock 1P+1D vs 2 aggregated; long ISL short OSL and the reverse | ITL p99, TTFT, transfer ms and bytes | M11 |
| EXP-08 | Backpressure under overload | Does the system shed load cleanly at 2x capacity? | open loop above capacity | 429 rate, accepted-request latency, queue depth | M7 |
| EXP-09 | Chaos | What happens to each request when a worker dies? | kill -9 one of 4 workers at t=30s; migration_limit 0 vs 3 | failed, migrated, hung (must be 0) | M8 |
<!-- /GENERATED:experiments -->
