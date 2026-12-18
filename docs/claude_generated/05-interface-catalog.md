<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# 05 - Interface Catalog

Every connection between components has an ID. Mode legend: **sync** = blocking call, **async** = awaitable/streaming, **event** = fire-and-forget, **control** = membership/lifecycle messages, **data** = bulk transfer, **gpu** = engine/GPU call.

Reserved (intentionally unused) IDs: `IF-015` merged into IF-014 during design (GPU kernel execution is not an interface Mini Dynamo controls); `IF-033` merged into IF-005 (cancellation travels as the CancellationToken argument)

## Summary

| ID | Name | Source | Destination | Type | Mode | Locality | Stability | Milestone |
|---|---|---|---|---|---|---|---|---|
| IF-001 | Completions API | X-CLIENT Client | C-01 Gateway | REST | sync | network | foundational | M5 |
| IF-002 | Health, readiness, models, status | X-CLIENT Client | C-01 Gateway | REST | sync | network | stable | M6 |
| IF-003 | validate | C-01 Gateway | C-02 RequestValidator | Direct function call | sync | in-process | stable | M5 |
| IF-004 | preprocess | C-01 Gateway | C-03 Preprocessor | Direct function call | sync | in-process | stable | M5 |
| IF-005 | submit | C-01 Gateway | C-04 RequestManager | Async function call returning a stream | async | in-process | foundational | M2 |
| IF-006 | route | C-04 RequestManager | C-05 Router | Rust trait (RoutingPolicy) behind a struct | sync | in-process | foundational | M6 |
| IF-007 | registry snapshot | C-05 Router | C-06 WorkerRegistry | Direct function call (shared state read) | sync | in-process | stable | M6 |
| IF-008 | find_matches | C-05 Router | C-07 KvIndexer | Async request/response over mpsc (actor) | async | in-process | evolving | M10 |
| IF-009 | generate (egress) | C-04 RequestManager | C-10 RequestPlaneClient | Async function call returning a stream | async | in-process | foundational | M4 |
| IF-010 | Request plane wire protocol | C-10 RequestPlaneClient | C-11 WorkerServer | TCP stream protocol | async | network | foundational | M4 |
| IF-011 | enqueue | C-11 WorkerServer | C-12 AdmissionScheduler | Async function call | async | in-process | stable | M7 |
| IF-012 | Engine trait | C-12 AdmissionScheduler | C-13 EngineAdapter | Rust trait | async | in-process | foundational | M2 |
| IF-013 | Sidecar generate API | C-13 EngineAdapter | C-17 VllmSidecar | REST (streaming) | async | loopback | evolving | M9 |
| IF-014 | vLLM AsyncLLM API | C-17 VllmSidecar | X-GPU GPU | GPU backend call (Python library) | gpu | in-process | evolving | M9 |
| IF-016 | Control plane: register / heartbeat / drain | C-15 WorkerAgent | C-09 ControlServer | TCP stream protocol (worker dials frontend) | control | network | foundational | M6 |
| IF-017 | registry apply | C-09 ControlServer | C-06 WorkerRegistry | Direct function call | sync | in-process | stable | M6 |
| IF-018 | engine KV events | C-13 EngineAdapter | C-15 WorkerAgent | Channel (event stream) | event | in-process | evolving | M10 |
| IF-019 | Event plane: KV events to frontend | C-15 WorkerAgent | C-09 ControlServer | TCP stream protocol (shares IF-016 connection in v1) | event | network | evolving | M10 |
| IF-020 | apply_event | C-09 ControlServer | C-07 KvIndexer | Channel (actor inbox) | event | in-process | evolving | M10 |
| IF-021 | remove_worker (index) | C-06 WorkerRegistry | C-07 KvIndexer | Event (channel) | event | in-process | stable | M10 |
| IF-022 | Sidecar KV event relay | C-17 VllmSidecar | C-13 EngineAdapter | REST (long-lived stream) | event | loopback | evolving | M10 |
| IF-023 | prefill | C-04 RequestManager | C-08 PrefillRouter | Async function call | async | in-process | evolving | M11 |
| IF-024 | route (prefill pool) | C-08 PrefillRouter | C-05 Router | Direct function call | sync | in-process | evolving | M11 |
| IF-025 | prefill hop dispatch | C-08 PrefillRouter | C-10 RequestPlaneClient | Async function call | async | in-process | evolving | M11 |
| IF-026 | KV pull protocol | C-16 KvTransferService | C-16 KvTransferService | TCP data transfer | data | network | evolving | M11 |
| IF-027 | fetch KV for decode | C-14 MockEngine | C-16 KvTransferService | Async function call | async | in-process | evolving | M11 |
| IF-028 | record metrics | C-04 RequestManager | C-18 Metrics | Direct function call | sync | in-process | stable | M3 |
| IF-029 | /metrics scrape | X-PROM Prometheus | C-18 Metrics | REST | sync | network | stable | M3 |
| IF-030 | Benchmark traffic | C-19 BenchClient | C-01 Gateway | REST | sync | network | stable | M3 |
| IF-031 | load config | C-15 WorkerAgent | C-21 Config | Direct function call | sync | in-process | stable | M1 |
| IF-032 | worker removed -> in-flight requests | C-06 WorkerRegistry | C-04 RequestManager | Event (broadcast channel) | event | in-process | stable | M8 |
| IF-034 | load snapshot / drain | C-15 WorkerAgent | C-12 AdmissionScheduler | Direct function call | sync | in-process | stable | M7 |
| IF-035 | engine health probe | C-15 WorkerAgent | C-13 EngineAdapter | Rust trait method | async | in-process | stable | M8 |
| IF-036 | tokenizer load | C-03 Preprocessor | X-MODEL Model Storage | File-based | data | in-process | stable | M9 |
| IF-037 | weights load | C-17 VllmSidecar | X-MODEL Model Storage | File-based | data | in-process | stable | M9 |

## Connection graph

Every edge carries its interface ID. Dotted = event, thick = data transfer.

```mermaid
flowchart LR
  subgraph G0["Frontend"]
    X_CLIENT(["X-CLIENT<br/>Client"])
    C_19["C-19<br/>BenchClient"]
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
  subgraph G1["Worker"]
    C_11["C-11<br/>WorkerServer"]
    C_12["C-12<br/>AdmissionScheduler"]
    C_13["C-13<br/>EngineAdapter"]
    C_14["C-14<br/>MockEngine"]
    C_15["C-15<br/>WorkerAgent"]
    C_16["C-16<br/>KvTransferService"]
  end
  subgraph G2["GPU + shared"]
    C_17["C-17<br/>VllmSidecar"]
    X_GPU(["X-GPU<br/>GPU"])
    X_MODEL(["X-MODEL<br/>Model Storage"])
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

## Interface dependency graph

An edge IF-a -> IF-b means a call through IF-a leads to a call through IF-b (a's destination is b's source). Red = foundational (freeze before coding), yellow = evolving.

```mermaid
flowchart LR
  IF_001["IF-001<br/>Completions API"]:::found
  IF_002["IF-002<br/>Health, readiness, models, status"]
  IF_003["IF-003<br/>validate"]
  IF_004["IF-004<br/>preprocess"]
  IF_005["IF-005<br/>submit"]:::found
  IF_006["IF-006<br/>route"]:::found
  IF_007["IF-007<br/>registry snapshot"]
  IF_008["IF-008<br/>find_matches"]:::evol
  IF_009["IF-009<br/>generate (egress)"]:::found
  IF_010["IF-010<br/>Request plane wire protocol"]:::found
  IF_011["IF-011<br/>enqueue"]
  IF_012["IF-012<br/>Engine trait"]:::found
  IF_013["IF-013<br/>Sidecar generate API"]:::evol
  IF_014["IF-014<br/>vLLM AsyncLLM API"]:::evol
  IF_016["IF-016<br/>Control plane: register / heartbeat / drain"]:::found
  IF_017["IF-017<br/>registry apply"]
  IF_018["IF-018<br/>engine KV events"]:::evol
  IF_019["IF-019<br/>Event plane: KV events to frontend"]:::evol
  IF_020["IF-020<br/>apply_event"]:::evol
  IF_021["IF-021<br/>remove_worker (index)"]
  IF_022["IF-022<br/>Sidecar KV event relay"]:::evol
  IF_023["IF-023<br/>prefill"]:::evol
  IF_024["IF-024<br/>route (prefill pool)"]:::evol
  IF_025["IF-025<br/>prefill hop dispatch"]:::evol
  IF_026["IF-026<br/>KV pull protocol"]:::evol
  IF_027["IF-027<br/>fetch KV for decode"]:::evol
  IF_028["IF-028<br/>record metrics"]
  IF_029["IF-029<br/>/metrics scrape"]
  IF_030["IF-030<br/>Benchmark traffic"]
  IF_031["IF-031<br/>load config"]
  IF_032["IF-032<br/>worker removed -> in-flight requests"]
  IF_034["IF-034<br/>load snapshot / drain"]
  IF_035["IF-035<br/>engine health probe"]
  IF_036["IF-036<br/>tokenizer load"]
  IF_037["IF-037<br/>weights load"]
  IF_001 --> IF_003
  IF_001 --> IF_004
  IF_001 --> IF_005
  IF_002 --> IF_003
  IF_002 --> IF_004
  IF_002 --> IF_005
  IF_004 --> IF_036
  IF_005 --> IF_006
  IF_005 --> IF_009
  IF_005 --> IF_023
  IF_005 --> IF_028
  IF_006 --> IF_007
  IF_006 --> IF_008
  IF_007 --> IF_021
  IF_007 --> IF_032
  IF_009 --> IF_010
  IF_010 --> IF_011
  IF_011 --> IF_012
  IF_012 --> IF_013
  IF_012 --> IF_018
  IF_013 --> IF_014
  IF_013 --> IF_022
  IF_013 --> IF_037
  IF_016 --> IF_017
  IF_016 --> IF_020
  IF_017 --> IF_021
  IF_017 --> IF_032
  IF_018 --> IF_016
  IF_018 --> IF_019
  IF_018 --> IF_031
  IF_018 --> IF_034
  IF_018 --> IF_035
  IF_019 --> IF_017
  IF_019 --> IF_020
  IF_022 --> IF_013
  IF_022 --> IF_018
  IF_023 --> IF_024
  IF_023 --> IF_025
  IF_024 --> IF_007
  IF_024 --> IF_008
  IF_025 --> IF_010
  IF_027 --> IF_026
  IF_030 --> IF_003
  IF_030 --> IF_004
  IF_030 --> IF_005
  IF_032 --> IF_006
  IF_032 --> IF_009
  IF_032 --> IF_023
  IF_032 --> IF_028
  IF_034 --> IF_012
  IF_035 --> IF_013
  IF_035 --> IF_018
  classDef found fill:#fde7e7,stroke:#c0392b
  classDef evol fill:#fff6d6,stroke:#b7950b
```

## Dependency analysis

| Class | Interfaces | Why |
|---|---|---|
| Foundational: finalize before implementation | IF-001, IF-005, IF-006, IF-009, IF-010, IF-012, IF-016 | Cross-process contracts or the spine of the request path; changing them touches several components and contract tests. |
| Stable: can evolve independently | IF-002, IF-003, IF-004, IF-007, IF-011, IF-017, IF-021, IF-028, IF-029, IF-030, IF-031, IF-032, IF-034, IF-035, IF-036, IF-037 | In-process calls with one caller, or simple external APIs. |
| Evolving: likely to change | IF-008, IF-013, IF-014, IF-018, IF-019, IF-020, IF-022, IF-023, IF-024, IF-025, IF-026, IF-027 | KV-aware and disaggregation milestones (M10-M11) and third-party engine APIs. |
| Coupling hot spots | IF-010, IF-012, IF-016 | Every request crosses IF-010 and IF-012; every worker depends on IF-016. |
| Potential bottlenecks | IF-007, IF-008, IF-010, IF-020 | Registry lock per route, single indexer actor, connection-per-request, KV event fan-in. Each has a metric and a planned mitigation (LIM-T01, LIM-T02). |

## Versioning and change rules

1. **Wire interfaces** (IF-010, IF-016, IF-019, IF-026) carry `v` in every frame. v1 has no negotiation: a mismatch is rejected (RULE-016). A breaking change bumps `v`, and both sides ship together (they compile against the same `md-protocol` crate).
2. **Additive changes** (new optional field with a default) are allowed without a version bump; receivers must ignore unknown fields (`#[serde(default)]`, no `deny_unknown_fields` on wire types).
3. **In-process traits** (IF-005, IF-006, IF-012) change only with all implementations in the same commit; the trait conformance tests (TS-008) must pass.
4. **Deprecation:** a field is marked deprecated in the catalog for one milestone before removal.
5. **Breaking-change process:** edit interfaces.json -> run `python3 tools/impact.py IF-xxx` -> update every listed component, test and doc -> regenerate -> PR description lists the impact output.
6. **Contract tests are mandatory:** every non-external interface must be referenced by at least one test in tests.json (enforced by tests/architecture).

## Contracts

### IF-001 Completions API

`X-CLIENT Client` &rarr; `C-01 Gateway`

| Field | Value |
|---|---|
| Source function | HTTP client |
| Destination module / function | md-frontend::http :: http::routes::completions |
| Type / mode / locality | REST / sync / network |
| Protocol | HTTP/1.1 POST /v1/completions; response application/json or text/event-stream |
| Request | DM-01 CompletionRequest |
| Response | OpenAI completion JSON, or SSE events `data: {choices:[{text,index,finish_reason}]}` ending with `data: [DONE]` |
| Required fields | model, prompt |
| Optional fields | max_tokens (default 128), temperature, top_p, stop, stream, seed, timeout_ms (MD extension), ignore_eos (MD extension, for benchmarks) |
| Validation | C-02 rules (NFR-021). Body <= 1 MiB. |
| Errors | 400 invalid, 401 missing API key (if enabled), 404 unknown model, 429 admission/all busy, 503 no worker, 504 deadline, 500 internal. Mid-stream failure: final SSE `event: error` with DM-19, then [DONE]. |
| Timeout | Server-side deadline = min(timeout_ms, server max). No idle timeout while tokens flow. |
| Retry | Client's choice. 429/503 carry Retry-After: 1. |
| Cancellation | Closing the connection cancels the request (FR-010). |
| Ordering | Tokens in generation order. |
| Delivery | At most once per token; a request either completes, or ends with an error event. |
| Requirements | FR-001, FR-002, FR-003, FR-004, FR-005, FR-010, FR-011, FR-017 |
| Tests | TS-001, TS-003, TS-004, TS-019, TS-027 |
| Stability / milestone | foundational / M5 |

```text
POST /v1/completions
{ "model": "mock-1", "prompt": "hello", "max_tokens": 16, "stream": true }
-> 200 text/event-stream
data: {"id":"cmpl-<request_id>","choices":[{"index":0,"text":" world","finish_reason":null}]}
...
data: {"id":"cmpl-<request_id>","choices":[{"index":0,"text":"","finish_reason":"length"}],"usage":{"prompt_tokens":1,"completion_tokens":16}}
data: [DONE]
```

### IF-002 Health, readiness, models, status

`X-CLIENT Client` &rarr; `C-01 Gateway`

| Field | Value |
|---|---|
| Source function | HTTP client / orchestrator |
| Destination module / function | md-frontend::http :: http::routes::{health,ready,models,status} |
| Type / mode / locality | REST / sync / network |
| Protocol | HTTP GET /health, /ready, /v1/models, /status |
| Request | none |
| Response | /health 200 if process alive; /ready 200 if >=1 Ready worker else 503; /v1/models OpenAI list; /status JSON: workers, states, queue depths, in-flight (FR-047) |
| Required fields | - |
| Optional fields | - |
| Validation | none |
| Errors | 503 from /ready when not routable. |
| Timeout | 1 s |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-007, FR-047 |
| Tests | TS-006 |
| Stability / milestone | stable / M6 |

```text
GET /ready -> 200 {"ready":true,"workers_ready":2}
GET /status -> 200 {"workers":[{"worker_id":"w-1","state":"Ready","role":"aggregated","queue_depth":0,"active":3}],"in_flight":3}
```

### IF-003 validate

`C-01 Gateway` &rarr; `C-02 RequestValidator`

| Field | Value |
|---|---|
| Source function | routes::completions |
| Destination module / function | md-frontend::validate :: validate::validate |
| Type / mode / locality | Direct function call / sync / in-process |
| Protocol | Rust fn |
| Request | &CompletionRequest (DM-01) |
| Response | Result<ValidRequest, ValidationError> |
| Required fields | model, prompt |
| Optional fields | - |
| Validation | Is the validation. |
| Errors | ValidationError lists every violated rule. |
| Timeout | n/a (pure, bounded) |
| Retry | never |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-002 |
| Tests | TS-002 |
| Stability / milestone | stable / M5 |

```text
pub fn validate(req: &CompletionRequest, limits: &Limits) -> Result<ValidRequest, ValidationError>;
```

### IF-004 preprocess

`C-01 Gateway` &rarr; `C-03 Preprocessor`

| Field | Value |
|---|---|
| Source function | routes::completions |
| Destination module / function | md-frontend::preprocess :: Preprocessor::preprocess |
| Type / mode / locality | Direct function call / sync / in-process |
| Protocol | Rust fn (may run in spawn_blocking) |
| Request | ValidRequest |
| Response | Result<PreprocessedRequest (DM-02), PreprocessError> |
| Required fields | - |
| Optional fields | - |
| Validation | Prompt token count <= max_prompt_tokens after tokenization. |
| Errors | PreprocessError::TooLong -> 400 |
| Timeout | n/a |
| Retry | never |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-006, FR-030 |
| Tests | TS-005, TS-036 |
| Stability / milestone | stable / M5 |

```text
impl Preprocessor {
  pub fn preprocess(&self, req: ValidRequest, request_id: RequestId, arrival: Instant) -> Result<PreprocessedRequest, PreprocessError>;
  pub fn detokenize(&self, ids: &[u32]) -> String; // incremental decoder per request in practice
}
```

### IF-005 submit

`C-01 Gateway` &rarr; `C-04 RequestManager`

| Field | Value |
|---|---|
| Source function | routes::completions |
| Destination module / function | md-frontend::lifecycle :: RequestManager::submit |
| Type / mode / locality | Async function call returning a stream / async / in-process |
| Protocol | Rust async fn -> mpsc::Receiver<ClientEvent> |
| Request | PreprocessedRequest (DM-02) + CancellationToken |
| Response | Result<TokenStream, SubmitError>; TokenStream yields DM-11 chunks then exactly one terminal item |
| Required fields | request_id, token_ids, max_tokens, deadline |
| Optional fields | sampling, stop |
| Validation | Already validated. |
| Errors | SubmitError::{Overloaded (429), NoWorkers (503)} before streaming; afterwards errors are stream items. |
| Timeout | Deadline in DM-02 enforced by RequestManager. |
| Retry | Internal (RULE-007), invisible to the Gateway. |
| Cancellation | Gateway cancels the token when the HTTP body is dropped (client disconnect). |
| Ordering | In order. |
| Delivery | Exactly one terminal item per stream (RULE-010). |
| Requirements | FR-004, FR-005, FR-008, FR-009, FR-010, FR-011, FR-027, FR-039 |
| Tests | TS-001, TS-004, TS-007, TS-009, TS-023, TS-026, TS-031, TS-034 |
| Stability / milestone | foundational / M2 |

```text
pub async fn submit(&self, req: PreprocessedRequest, cancel: CancellationToken) -> Result<mpsc::Receiver<ClientEvent>, SubmitError>;
pub enum ClientEvent { Token(TokenChunk), Finished{reason: FinishReason, usage: Usage}, Failed(ErrorInfo) }
```

### IF-006 route

`C-04 RequestManager` &rarr; `C-05 Router`

| Field | Value |
|---|---|
| Source function | dispatch::run_attempt |
| Destination module / function | md-frontend::router :: Router::route |
| Type / mode / locality | Rust trait (RoutingPolicy) behind a struct / sync / in-process |
| Protocol | Rust fn |
| Request | RouteQuery { request_id, role, block_hashes, isl_tokens, exclude: Vec<WorkerId> } |
| Response | Result<RoutingDecision (DM-09), RouteError> |
| Required fields | role |
| Optional fields | block_hashes (kv_aware only), exclude (retries) |
| Validation | n/a |
| Errors | RouteError::NoWorkers \| AllBusy |
| Timeout | n/a (non-blocking) |
| Retry | Caller decides. |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | Booking (optimistic +1 active, +isl prefill tokens) applied atomically with the decision; released by RoutingDecision::release() on terminal state. |
| Requirements | FR-012, FR-013, FR-014, FR-015, FR-016, FR-017, FR-018, FR-040 |
| Tests | TS-015, TS-016, TS-017, TS-018, TS-019, TS-020, TS-031, TS-047 |
| Stability / milestone | foundational / M6 |

```text
pub trait RoutingPolicy: Send + Sync {
  fn select(&self, q: &RouteQuery, workers: &[WorkerView], overlap: Option<&OverlapScores>) -> Result<WorkerId, RouteError>;
}
impl Router { pub fn route(&self, q: &RouteQuery) -> Result<RoutingDecision, RouteError>; }
```

### IF-007 registry snapshot

`C-05 Router` &rarr; `C-06 WorkerRegistry`

| Field | Value |
|---|---|
| Source function | Router::route |
| Destination module / function | md-frontend::registry :: WorkerRegistry::snapshot |
| Type / mode / locality | Direct function call (shared state read) / sync / in-process |
| Protocol | Arc<RwLock<..>> read |
| Request | role filter |
| Response | Vec<WorkerView> (id, addr, state, role, load DM-08, booked load) |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | none |
| Timeout | lock held only to clone |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | Snapshot is linearizable with registry writes. |
| Delivery | n/a |
| Requirements | FR-013, FR-015 |
| Tests | TS-015, TS-017 |
| Stability / milestone | stable / M6 |

```text
pub fn snapshot(&self, role: Role) -> Vec<WorkerView>;
```

### IF-008 find_matches

`C-05 Router` &rarr; `C-07 KvIndexer`

| Field | Value |
|---|---|
| Source function | KvAwarePolicy::select |
| Destination module / function | md-frontend::kv_index :: KvIndexer::find_matches |
| Type / mode / locality | Async request/response over mpsc (actor) / async / in-process |
| Protocol | tokio mpsc + oneshot |
| Request | Vec<BlockHash> (chained, DM-02.block_hashes) |
| Response | OverlapScores (DM-15): worker_id -> number of leading blocks matched |
| Required fields | block_hashes |
| Optional fields | - |
| Validation | n/a |
| Errors | Indexer channel closed -> treat as zero overlap and log (routing degrades to load-only). |
| Timeout | 5 ms; on timeout treat as zero overlap |
| Retry | no |
| Cancellation | dropped oneshot |
| Ordering | Sees all events applied before the query was enqueued. |
| Delivery | n/a |
| Requirements | FR-016, FR-032 |
| Tests | TS-018, TS-038, TS-047 |
| Stability / milestone | evolving / M10 |

```text
pub async fn find_matches(&self, hashes: Vec<BlockHash>) -> OverlapScores;
```

### IF-009 generate (egress)

`C-04 RequestManager` &rarr; `C-10 RequestPlaneClient`

| Field | Value |
|---|---|
| Source function | dispatch::run_attempt |
| Destination module / function | md-frontend::egress :: RequestPlaneClient::generate |
| Type / mode / locality | Async function call returning a stream / async / in-process |
| Protocol | Rust async fn |
| Request | WorkerAddr + GenerateRequest (DM-10) + CancellationToken |
| Response | Result<impl Stream<Item = Result<ResponseFrame (DM-11), TransportError>>, TransportError> |
| Required fields | addr, request |
| Optional fields | - |
| Validation | n/a |
| Errors | TransportError::{CannotConnect, Disconnected, StreamIncomplete, Protocol} |
| Timeout | connect 1 s; first frame bounded by request deadline |
| Retry | none here |
| Cancellation | On cancel: send Cancel frame, then close socket after 100 ms |
| Ordering | Frames in order. |
| Delivery | n/a |
| Requirements | FR-010, FR-012, FR-024, FR-027 |
| Tests | TS-011, TS-027, TS-032 |
| Stability / milestone | foundational / M4 |

```text
pub async fn generate(&self, addr: SocketAddr, req: GenerateRequest, cancel: CancellationToken) -> Result<ResponseStream, TransportError>;
```

### IF-010 Request plane wire protocol

`C-10 RequestPlaneClient` &rarr; `C-11 WorkerServer`

| Field | Value |
|---|---|
| Source function | RequestPlaneClient::generate |
| Destination module / function | md-worker::ingress :: WorkerServer::handle_conn |
| Type / mode / locality | TCP stream protocol / async / network |
| Protocol | TCP; frames = u32 BE length + JSON envelope {v:1,type,payload} (DM-18) |
| Request | Frame Generate{GenerateRequest DM-10}; later optional Frame Cancel{request_id} |
| Response | Frame Accepted, then Frame Token{TokenChunk DM-11}*, then exactly one Frame Done{finish_reason, usage} or Frame Error{ErrorInfo DM-19} |
| Required fields | v, type, payload |
| Optional fields | - |
| Validation | v must equal 1; max frame 16 MiB; unknown type -> Error{protocol} + close. |
| Errors | Error frame before Accepted: overloaded \| worker_unavailable \| wrong_role (retryable: true). Error after tokens: engine_error \| oom (retryable: false unless migration enabled). Socket close without Done/Error = StreamIncomplete. |
| Timeout | Worker enforces the deadline carried in GenerateRequest and sends Error{deadline_exceeded}. |
| Retry | Never at this layer. |
| Cancellation | Cancel frame or socket close -> worker cancels the engine request within one engine step (RULE-005). |
| Ordering | TCP order. Token.index is strictly increasing from 0 within an attempt. |
| Delivery | At most once. Exactly one terminal frame on a healthy connection. |
| Requirements | FR-009, FR-010, FR-024, FR-027, FR-028, FR-035 |
| Tests | TS-010, TS-011, TS-022, TS-026, TS-027, TS-028, TS-030, TS-032 |
| Stability / milestone | foundational / M4 |

```text
-> {"v":1,"type":"generate","payload":{GenerateRequest}}
<- {"v":1,"type":"accepted","payload":{"request_id":"..","queue_position":0}}
<- {"v":1,"type":"token","payload":{"request_id":"..","index":0,"token_ids":[318]}}
<- {"v":1,"type":"done","payload":{"finish_reason":"length","usage":{...}}}
```

### IF-011 enqueue

`C-11 WorkerServer` &rarr; `C-12 AdmissionScheduler`

| Field | Value |
|---|---|
| Source function | WorkerServer::handle_conn |
| Destination module / function | md-worker::admission :: AdmissionScheduler::enqueue |
| Type / mode / locality | Async function call / async / in-process |
| Protocol | Rust async fn; response via mpsc |
| Request | WorkItem (DM-12) incl. CancellationToken |
| Response | Result<mpsc::Receiver<EngineOutput>, Rejected> |
| Required fields | request, cancel |
| Optional fields | - |
| Validation | Deadline not already passed. |
| Errors | Rejected::{Overloaded, Draining, DeadlineExceeded} |
| Timeout | returns immediately (non-blocking admission) |
| Retry | n/a |
| Cancellation | Queued item removed when token cancelled |
| Ordering | FCFS among admitted items. |
| Delivery | n/a |
| Requirements | FR-009, FR-035, FR-036, FR-037 |
| Tests | TS-009, TS-022, TS-023, TS-024, TS-026, TS-031 |
| Stability / milestone | stable / M7 |

```text
pub fn enqueue(&self, item: WorkItem) -> Result<mpsc::Receiver<EngineOutput>, Rejected>;
```

### IF-012 Engine trait

`C-12 AdmissionScheduler` &rarr; `C-13 EngineAdapter`

| Field | Value |
|---|---|
| Source function | AdmissionScheduler::dispatch_loop |
| Destination module / function | md-worker::engine :: Engine::generate |
| Type / mode / locality | Rust trait / async / in-process |
| Protocol | async trait returning a Stream |
| Request | EngineRequest { request_id, token_ids, sampling, max_tokens, kv_handle: Option<KvHandle> } |
| Response | Stream<EngineOutput> = Token(Vec<u32>) \| Finished(reason, usage) \| Error(ErrorInfo) |
| Required fields | request_id, token_ids, max_tokens |
| Optional fields | kv_handle (decode role) |
| Validation | n/a |
| Errors | EngineOutput::Error |
| Timeout | Scheduler cancels on deadline |
| Retry | no |
| Cancellation | CancellationToken; implementations must observe it every step and call abort |
| Ordering | In order. |
| Delivery | Exactly one terminal item. |
| Requirements | FR-010, FR-024, FR-025, FR-026, FR-027, FR-029, FR-036 |
| Tests | TS-008, TS-009, TS-025, TS-027, TS-031, TS-039 |
| Stability / milestone | foundational / M2 |

```text
#[async_trait]
pub trait Engine: Send + Sync + 'static {
  async fn generate(&self, req: EngineRequest, cancel: CancellationToken) -> Result<BoxStream<'static, EngineOutput>, EngineError>;
  async fn health_probe(&self) -> Result<(), EngineError>;
  fn capacity(&self) -> KvCapacity;           // total/free blocks
  fn kv_events(&self) -> mpsc::Receiver<KvEvent>; // taken once by WorkerAgent
}
```

### IF-013 Sidecar generate API

`C-13 EngineAdapter` &rarr; `C-17 VllmSidecar`

| Field | Value |
|---|---|
| Source function | RemoteVllmEngine::generate |
| Destination module / function | python/md_engine_vllm/server.py :: server.generate |
| Type / mode / locality | REST (streaming) / async / loopback |
| Protocol | HTTP/1.1 POST /generate on 127.0.0.1, chunked NDJSON response; POST /abort/{request_id} |
| Request | {request_id, prompt_token_ids, sampling:{temperature,top_p,seed,max_tokens,ignore_eos,stop_token_ids}} |
| Response | NDJSON lines {"token_ids":[..]} ... then {"finish_reason":..,"usage":..} or {"error":{code,message}} |
| Required fields | request_id, prompt_token_ids, sampling.max_tokens |
| Optional fields | sampling.* |
| Validation | Sidecar validates against vLLM limits (max_model_len). |
| Errors | HTTP 4xx before stream; error line during stream; connection drop = engine_dead |
| Timeout | connect 500 ms |
| Retry | no |
| Cancellation | Rust side drops the response body AND calls /abort (vLLM also aborts on disconnect) |
| Ordering | In order. |
| Delivery | Exactly one terminal line on success. |
| Requirements | FR-026, FR-029 |
| Tests | TS-040, TS-041, TS-042 |
| Stability / milestone | evolving / M9 |

```text
POST /generate {"request_id":"r1","prompt_token_ids":[1,2,3],"sampling":{"max_tokens":8,"temperature":0}}
<- {"token_ids":[42]}
<- {"finish_reason":"length","usage":{"prompt_tokens":3,"completion_tokens":8}}
```

### IF-014 vLLM AsyncLLM API

`C-17 VllmSidecar` &rarr; `X-GPU GPU`

| Field | Value |
|---|---|
| Source function | server.generate |
| Destination module / function | vllm (third party) :: vllm.v1.engine.async_llm.AsyncLLM.generate / abort |
| Type / mode / locality | GPU backend call (Python library) / gpu / in-process |
| Protocol | In-process Python async generator; vLLM drives CUDA kernels |
| Request | TokensPrompt(prompt_token_ids), SamplingParams, request_id |
| Response | async iterator of RequestOutput (cumulative or delta token ids) |
| Required fields | - |
| Optional fields | - |
| Validation | vLLM |
| Errors | Python exceptions (EngineDeadError, ValueError) |
| Timeout | none in vLLM |
| Retry | no |
| Cancellation | AsyncLLM.abort(request_id) |
| Ordering | In order |
| Delivery | n/a |
| Requirements | FR-026 |
| Tests | TS-040, TS-041 |
| Stability / milestone | evolving / M9 |

```text
Third-party. Pin the vLLM version in python/pyproject.toml; check the exact class path against that version.
```

### IF-016 Control plane: register / heartbeat / drain

`C-15 WorkerAgent` &rarr; `C-09 ControlServer`

| Field | Value |
|---|---|
| Source function | WorkerAgent::run_control_loop |
| Destination module / function | md-frontend::control :: ControlServer::handle_worker |
| Type / mode / locality | TCP stream protocol (worker dials frontend) / control / network |
| Protocol | TCP; same framing as IF-010 (DM-18) |
| Request | Frame Register{WorkerRegistration DM-05}; Frame Heartbeat{LoadReport DM-08} every heartbeat_ms; Frame Draining; Frame Deregister |
| Response | Frame RegisterAck{lease_ttl_ms, heartbeat_ms} or RegisterReject{reason} |
| Required fields | worker_id, protocol_version, role, request_addr, model |
| Optional fields | gpu (index, name, memory), kv_block_size, kv_capacity_blocks |
| Validation | protocol_version == 1; model == served model; worker_id unique (first-wins). |
| Errors | RegisterReject then close. Missing heartbeats -> lease expiry (RULE-012). |
| Timeout | Register must be acked within 2 s or worker retries. |
| Retry | Worker reconnects with exponential backoff 100 ms -> 5 s, then re-registers from scratch. |
| Cancellation | Closing the connection = worker gone (Unavailable immediately). |
| Ordering | Per connection, in order. |
| Delivery | At most once; heartbeats are idempotent snapshots so loss is harmless. |
| Requirements | FR-019, FR-020, FR-021, FR-022, FR-023, FR-038, FR-040 |
| Tests | TS-010, TS-012, TS-014, TS-021, TS-029, TS-030, TS-032, TS-033, TS-035 |
| Stability / milestone | foundational / M6 |

```text
-> {"v":1,"type":"register","payload":{"worker_id":"w-1","protocol_version":1,"role":"aggregated","model":"mock-1","request_addr":"127.0.0.1:9001","kv_block_size":16,"kv_capacity_blocks":4096}}
<- {"v":1,"type":"register_ack","payload":{"lease_ttl_ms":3000,"heartbeat_ms":1000}}
-> {"v":1,"type":"heartbeat","payload":{LoadReport}}
```

### IF-017 registry apply

`C-09 ControlServer` &rarr; `C-06 WorkerRegistry`

| Field | Value |
|---|---|
| Source function | ControlServer::handle_worker |
| Destination module / function | md-frontend::registry :: WorkerRegistry::apply |
| Type / mode / locality | Direct function call / sync / in-process |
| Protocol | Rust fn (write lock) |
| Request | RegistryEvent::{Register(DM-05), Heartbeat(worker_id, DM-08), Draining(worker_id), Deregister(worker_id), ConnectionLost(worker_id)} |
| Response | Result<(), RegistryError> |
| Required fields | - |
| Optional fields | - |
| Validation | State machine DM-07 transitions only. |
| Errors | RegistryError::DuplicateWorker \| InvalidTransition |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | Per worker, in arrival order. |
| Delivery | n/a |
| Requirements | FR-019, FR-020, FR-022, FR-023 |
| Tests | TS-012, TS-013, TS-032 |
| Stability / milestone | stable / M6 |

```text
pub fn apply(&self, ev: RegistryEvent) -> Result<(), RegistryError>;
```

### IF-018 engine KV events

`C-13 EngineAdapter` &rarr; `C-15 WorkerAgent`

| Field | Value |
|---|---|
| Source function | Engine::kv_events |
| Destination module / function | md-worker::agent :: WorkerAgent::forward_kv_events |
| Type / mode / locality | Channel (event stream) / event / in-process |
| Protocol | tokio mpsc (bounded 4096) |
| Request | KvEvent (DM-13) |
| Response | none |
| Required fields | event_id, data |
| Optional fields | - |
| Validation | event_id strictly increasing per worker. |
| Errors | Channel full: engine drops the event and the next event carries a gap; agent sends Cleared+resync (MockEngine: full Stored snapshot). |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | Strict per worker. |
| Delivery | At most once (gap-detectable). |
| Requirements | FR-031, FR-034 |
| Tests | TS-037, TS-052 |
| Stability / milestone | evolving / M10 |

```text
pub enum KvEventData { Stored{ parent_hash: Option<BlockHash>, blocks: Vec<BlockHash> }, Removed{ blocks: Vec<BlockHash> }, Cleared }
```

### IF-019 Event plane: KV events to frontend

`C-15 WorkerAgent` &rarr; `C-09 ControlServer`

| Field | Value |
|---|---|
| Source function | WorkerAgent::forward_kv_events |
| Destination module / function | md-frontend::control :: ControlServer::handle_worker |
| Type / mode / locality | TCP stream protocol (shares IF-016 connection in v1) / event / network |
| Protocol | Frame KvEvents{worker_id, events: Vec<KvEvent>} batched every 10 ms or 64 events |
| Request | Vec<KvEvent> (DM-13) |
| Response | none (fire and forget) |
| Required fields | worker_id, events |
| Optional fields | - |
| Validation | event_id continuity per worker. |
| Errors | Gap detected -> frontend marks worker index stale and waits for Cleared. |
| Timeout | n/a |
| Retry | no |
| Cancellation | n/a |
| Ordering | Strict per worker. |
| Delivery | At most once. |
| Requirements | FR-031, FR-032 |
| Tests | TS-038 |
| Stability / milestone | evolving / M10 |

```text
-> {"v":1,"type":"kv_events","payload":{"worker_id":"w-1","events":[{"event_id":17,"data":{"stored":{"parent_hash":null,"blocks":[123,456]}}}]}}
```

### IF-020 apply_event

`C-09 ControlServer` &rarr; `C-07 KvIndexer`

| Field | Value |
|---|---|
| Source function | ControlServer::handle_worker |
| Destination module / function | md-frontend::kv_index :: KvIndexer::apply_event |
| Type / mode / locality | Channel (actor inbox) / event / in-process |
| Protocol | tokio mpsc (bounded) |
| Request | RouterEvent { worker_id, KvEvent } |
| Response | none |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | Inbox full -> drop and mark worker stale |
| Timeout | n/a |
| Retry | no |
| Cancellation | n/a |
| Ordering | Per worker. |
| Delivery | At most once. |
| Requirements | FR-032 |
| Tests | TS-038 |
| Stability / milestone | evolving / M10 |

```text
pub fn apply_event(&self, ev: RouterEvent); // try_send
```

### IF-021 remove_worker (index)

`C-06 WorkerRegistry` &rarr; `C-07 KvIndexer`

| Field | Value |
|---|---|
| Source function | WorkerRegistry::remove |
| Destination module / function | md-frontend::kv_index :: KvIndexer::remove_worker |
| Type / mode / locality | Event (channel) / event / in-process |
| Protocol | tokio mpsc |
| Request | worker_id |
| Response | none |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | none |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | After all earlier events of that worker. |
| Delivery | Must not be dropped (unbounded control lane). |
| Requirements | FR-023, FR-033 |
| Tests | TS-038 |
| Stability / milestone | stable / M10 |

```text
pub fn remove_worker(&self, id: WorkerId);
```

### IF-022 Sidecar KV event relay

`C-17 VllmSidecar` &rarr; `C-13 EngineAdapter`

| Field | Value |
|---|---|
| Source function | kv_events.relay |
| Destination module / function | md-worker::engine::remote_vllm :: RemoteVllmEngine::kv_event_loop |
| Type / mode / locality | REST (long-lived stream) / event / loopback |
| Protocol | HTTP GET /kv_events, NDJSON; sidecar subscribes to vLLM's KV event publisher (ZMQ) internally |
| Request | none |
| Response | NDJSON KvEvent lines (block hashes re-computed by Mini Dynamo's hash function from token ids, so frontend and engine agree) |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | Stream drop -> worker emits Cleared and reconnects. |
| Timeout | n/a |
| Retry | reconnect with backoff |
| Cancellation | n/a |
| Ordering | vLLM order. |
| Delivery | At most once. |
| Requirements | FR-031 |
| Tests | TS-043, TS-052 |
| Stability / milestone | evolving / M10 |

```text
GET /kv_events -> {"event_id":1,"data":{"stored":{"parent_hash":null,"blocks":[..],"token_ids":[..]}}}
Open question OQ-04: vLLM hashes blocks with its own function; the sidecar must translate using token_ids.
```

### IF-023 prefill

`C-04 RequestManager` &rarr; `C-08 PrefillRouter`

| Field | Value |
|---|---|
| Source function | dispatch::run_attempt |
| Destination module / function | md-frontend::disagg :: PrefillRouter::prefill |
| Type / mode / locality | Async function call / async / in-process |
| Protocol | Rust async fn |
| Request | &PreprocessedRequest (DM-02) |
| Response | PrefillOutcome::{Remote(KvHandle DM-16), Local, Failed(ErrorInfo)} |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | Failed -> caller sends decode request without handle (local prefill) |
| Timeout | prefill_timeout_ms (default 10 s) and request deadline |
| Retry | no (fallback instead) |
| Cancellation | Client cancel before handle returned -> cancel prefill; after -> let TTL reclaim |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-040, FR-041, FR-043 |
| Tests | TS-044 |
| Stability / milestone | evolving / M11 |

```text
pub async fn prefill(&self, req: &PreprocessedRequest, cancel: CancellationToken) -> PrefillOutcome;
```

### IF-024 route (prefill pool)

`C-08 PrefillRouter` &rarr; `C-05 Router`

| Field | Value |
|---|---|
| Source function | PrefillRouter::prefill |
| Destination module / function | md-frontend::router :: Router::route |
| Type / mode / locality | Direct function call / sync / in-process |
| Protocol | Rust fn |
| Request | RouteQuery { role: Prefill, .. } |
| Response | Result<RoutingDecision, RouteError> |
| Required fields | role |
| Optional fields | - |
| Validation | n/a |
| Errors | NoWorkers -> PrefillOutcome::Local |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-041 |
| Tests | TS-044 |
| Stability / milestone | evolving / M11 |

```text
Same signature as IF-006 with role = Role::Prefill.
```

### IF-025 prefill hop dispatch

`C-08 PrefillRouter` &rarr; `C-10 RequestPlaneClient`

| Field | Value |
|---|---|
| Source function | PrefillRouter::prefill |
| Destination module / function | md-frontend::egress :: RequestPlaneClient::generate |
| Type / mode / locality | Async function call / async / in-process |
| Protocol | Rust async fn (then IF-010 on the wire) |
| Request | GenerateRequest with max_tokens = 1, phase = prefill |
| Response | Done frame carrying kv_handle (DM-16) |
| Required fields | phase |
| Optional fields | - |
| Validation | Done without kv_handle on a prefill worker = protocol error |
| Errors | as IF-009 |
| Timeout | prefill_timeout_ms |
| Retry | no |
| Cancellation | as IF-009 |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-041 |
| Tests | TS-044 |
| Stability / milestone | evolving / M11 |

```text
Reuses IF-009 with GenerateRequest.phase = Phase::Prefill.
```

### IF-026 KV pull protocol

`C-16 KvTransferService` &rarr; `C-16 KvTransferService`

| Field | Value |
|---|---|
| Source function | KvTransferClient::pull (decode worker) |
| Destination module / function | md-worker::kv_transfer :: KvTransferServer::serve (prefill worker) |
| Type / mode / locality | TCP data transfer / data / network |
| Protocol | TCP; Frame Pull{transfer_id}; reply Frame BlockData{seq, block_hash, bytes}* then Frame PullDone{num_blocks}; decode sends Frame Release{transfer_id} |
| Request | transfer_id (from KvHandle DM-16) |
| Response | Block payloads |
| Required fields | transfer_id |
| Optional fields | - |
| Validation | Every block_hash in the handle must arrive; byte size checked. |
| Errors | Unknown/expired transfer_id -> Error{kv_handle_expired}; disconnect -> decode falls back to local prefill |
| Timeout | kv_transfer_timeout_ms (default 5 s) |
| Retry | no |
| Cancellation | Closing the socket aborts; staged blocks freed on TTL |
| Ordering | seq increasing. |
| Delivery | All or nothing from the decode worker's point of view. |
| Requirements | FR-042, FR-043 |
| Tests | TS-044 |
| Stability / milestone | evolving / M11 |

```text
Source and destination are two instances of the same component (decode-side client, prefill-side server).
```

### IF-027 fetch KV for decode

`C-14 MockEngine` &rarr; `C-16 KvTransferService`

| Field | Value |
|---|---|
| Source function | MockEngine::admit_decode |
| Destination module / function | md-worker::kv_transfer :: KvTransferService::pull |
| Type / mode / locality | Async function call / async / in-process |
| Protocol | Rust async fn |
| Request | KvHandle (DM-16) |
| Response | Result<Vec<BlockHash>, KvTransferError> (blocks now resident locally) |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | KvTransferError -> engine runs local prefill |
| Timeout | kv_transfer_timeout_ms |
| Retry | no |
| Cancellation | CancellationToken |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-042, FR-043 |
| Tests | TS-044 |
| Stability / milestone | evolving / M11 |

```text
pub async fn pull(&self, h: &KvHandle, cancel: CancellationToken) -> Result<Vec<BlockHash>, KvTransferError>;
```

### IF-028 record metrics

`C-04 RequestManager` &rarr; `C-18 Metrics` (also called by C-01, C-05, C-06, C-07, C-11, C-12, C-14, C-15, C-16)

| Field | Value |
|---|---|
| Source function | various |
| Destination module / function | md-metrics :: md_metrics::{counter!, histogram!, gauge!} |
| Type / mode / locality | Direct function call / sync / in-process |
| Protocol | Rust fn (atomics) |
| Request | metric name + labels + value |
| Response | none |
| Required fields | - |
| Optional fields | - |
| Validation | Names must exist in the metric catalog (test TS-046). |
| Errors | none at runtime |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-044, FR-046 |
| Tests | TS-045, TS-046 |
| Stability / milestone | stable / M3 |

```text
Labels are bounded: worker_id, role, policy, code. Never request_id (cardinality).
```

### IF-029 /metrics scrape

`X-PROM Prometheus` &rarr; `C-18 Metrics`

| Field | Value |
|---|---|
| Source function | Prometheus scraper |
| Destination module / function | md-metrics :: md_metrics::serve |
| Type / mode / locality | REST / sync / network |
| Protocol | HTTP GET /metrics (Prometheus text format) |
| Request | none |
| Response | text/plain exposition format |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | n/a |
| Timeout | scrape timeout 5 s |
| Retry | next scrape |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-044 |
| Tests | TS-046 |
| Stability / milestone | stable / M3 |

```text
md_frontend_requests_total{code="ok"} 120
md_frontend_ttft_seconds_bucket{le="0.1"} 80
```

### IF-030 Benchmark traffic

`C-19 BenchClient` &rarr; `C-01 Gateway`

| Field | Value |
|---|---|
| Source function | runner::send |
| Destination module / function | md-frontend::http :: http::routes::completions |
| Type / mode / locality | REST / sync / network |
| Protocol | Same as IF-001 (stream=true always; ignore_eos=true for fixed OSL) |
| Request | DM-01 with x-md-bench-run header |
| Response | SSE as IF-001 |
| Required fields | - |
| Optional fields | - |
| Validation | as IF-001 |
| Errors | as IF-001; recorded, never retried |
| Timeout | client timeout = request timeout + 5 s |
| Retry | never |
| Cancellation | Bench can cancel a fraction of requests to exercise FR-010 (EXP-09) |
| Ordering | as IF-001 |
| Delivery | as IF-001 |
| Requirements | FR-048, FR-049, FR-050 |
| Tests | TS-048, TS-049, TS-053 |
| Stability / milestone | stable / M3 |

```text
Contract identical to IF-001; listed separately so benchmark-only fields are traceable.
```

### IF-031 load config

`C-15 WorkerAgent` &rarr; `C-21 Config` (also called by C-01, C-19)

| Field | Value |
|---|---|
| Source function | main |
| Destination module / function | md-config :: md_config::load |
| Type / mode / locality | Direct function call / sync / in-process |
| Protocol | Rust fn at startup |
| Request | path + environment |
| Response | Result<Config, ConfigError> |
| Required fields | - |
| Optional fields | - |
| Validation | All fields validated |
| Errors | ConfigError lists all problems; process exits 2 |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | NFR-020 |
| Tests | TS-050, TS-051 |
| Stability / milestone | stable / M1 |

```text
pub fn load<T: DeserializeOwned + Validate>(path: Option<&Path>, env_prefix: &str) -> Result<T, ConfigError>;
```

### IF-032 worker removed -> in-flight requests

`C-06 WorkerRegistry` &rarr; `C-04 RequestManager`

| Field | Value |
|---|---|
| Source function | WorkerRegistry::remove |
| Destination module / function | md-frontend::lifecycle :: RequestManager::on_worker_removed |
| Type / mode / locality | Event (broadcast channel) / event / in-process |
| Protocol | tokio broadcast |
| Request | WorkerEvent::Removed(worker_id) |
| Response | none |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | Lagged receiver -> RequestManager rescans registry |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | Best effort; the request stream itself also fails on disconnect, so this is a faster second signal, not the only one. |
| Requirements | FR-012, FR-023 |
| Tests | TS-032 |
| Stability / milestone | stable / M8 |

```text
pub fn subscribe(&self) -> broadcast::Receiver<WorkerEvent>;
```

### IF-034 load snapshot / drain

`C-15 WorkerAgent` &rarr; `C-12 AdmissionScheduler`

| Field | Value |
|---|---|
| Source function | WorkerAgent::heartbeat_tick / on_sigterm |
| Destination module / function | md-worker::admission :: AdmissionScheduler::{load, drain} |
| Type / mode / locality | Direct function call / sync / in-process |
| Protocol | Rust fn |
| Request | none |
| Response | LoadReport (DM-08) \| DrainHandle (awaits in-flight == 0) |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | none |
| Timeout | drain bounded by grace period |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-022, FR-038 |
| Tests | TS-021, TS-029 |
| Stability / milestone | stable / M7 |

```text
pub fn load(&self) -> LoadReport;
pub fn drain(&self) -> impl Future<Output = ()>; // stops admission, resolves when in-flight is 0
```

### IF-035 engine health probe

`C-15 WorkerAgent` &rarr; `C-13 EngineAdapter`

| Field | Value |
|---|---|
| Source function | WorkerAgent::startup / health_tick |
| Destination module / function | md-worker::engine :: Engine::health_probe |
| Type / mode / locality | Rust trait method / async / in-process |
| Protocol | async fn (RemoteVllmEngine: GET /health -> 1-token canary generate) |
| Request | none |
| Response | Result<(), EngineError> |
| Required fields | - |
| Optional fields | - |
| Validation | n/a |
| Errors | 3 consecutive failures -> worker Failed, Deregister |
| Timeout | health_timeout_ms (default 10 s; first probe after model load may need longer) |
| Retry | every health_interval when idle |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-021, FR-028 |
| Tests | TS-014, TS-028, TS-040 |
| Stability / milestone | stable / M8 |

```text
Canary only runs when the worker has been idle for health_interval, like Dynamo's canary health check (lib/runtime/src/health_check.rs).
```

### IF-036 tokenizer load

`C-03 Preprocessor` &rarr; `X-MODEL Model Storage`

| Field | Value |
|---|---|
| Source function | Preprocessor::new |
| Destination module / function | HF cache :: filesystem |
| Type / mode / locality | File-based / data / in-process |
| Protocol | read tokenizer.json (tokenizers crate) |
| Request | model path |
| Response | Tokenizer |
| Required fields | - |
| Optional fields | - |
| Validation | File exists and parses |
| Errors | abort startup |
| Timeout | n/a |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-006 |
| Tests | TS-005 |
| Stability / milestone | stable / M9 |

```text
Mock mode uses a byte-level tokenizer and needs no files.
```

### IF-037 weights load

`C-17 VllmSidecar` &rarr; `X-MODEL Model Storage`

| Field | Value |
|---|---|
| Source function | server.startup |
| Destination module / function | HF cache :: filesystem |
| Type / mode / locality | File-based / data / in-process |
| Protocol | vLLM loads safetensors |
| Request | model id/path |
| Response | weights on GPU |
| Required fields | - |
| Optional fields | - |
| Validation | vLLM |
| Errors | abort startup (worker never registers) |
| Timeout | startup_timeout (default 600 s) |
| Retry | n/a |
| Cancellation | n/a |
| Ordering | n/a |
| Delivery | n/a |
| Requirements | FR-026 |
| Tests | TS-040 |
| Stability / milestone | stable / M9 |

```text
HF_TOKEN from environment only (NFR-023).
```

