<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# 04 - Component Catalog

Every component of Mini Dynamo. Incoming/outgoing interfaces, requirements and tests are derived from the data model, so they are always consistent with the interface catalog and traceability matrix.

## Containers (processes)

| ID | Name | Technology | Purpose | Protocol | Failure behavior | Components |
|---|---|---|---|---|---|---|
| CT-01 | md-frontend | Rust, tokio, axum | The single entry point. Accepts client requests, owns the request lifecycle, keeps the worker registry and KV prefix index, and routes each request to a worker. | HTTP/1.1 + SSE (public); length-prefixed JSON frames over TCP (internal) | Single point of failure in v1. In-flight requests fail; workers keep running and re-register when it returns (RULE-012, NFR-011). | C-01, C-02, C-03, C-04, C-05, C-06, C-07, C-08, C-09, C-10, C-18, C-20, C-21 |
| CT-02 | md-worker | Rust, tokio | One process per engine instance (one per GPU when a real engine is used). Exposes a request-plane endpoint, applies admission control, drives the engine, and reports load and KV events. | Length-prefixed JSON frames over TCP | Crash ends its request streams (frontend sees a disconnect, FR-012) and its control connection (registry removes it, FR-023). | C-11, C-12, C-13, C-14, C-15, C-16, C-18, C-20, C-21 |
| CT-03 | md-engine-vllm | Python 3.11, vLLM AsyncLLM, FastAPI/uvicorn | Thin sidecar that owns the GPU and runs the real model. Exists because vLLM is a Python library; the Rust worker talks to it over localhost. | HTTP/1.1 chunked NDJSON on loopback | If it dies the worker's engine health probe fails; the worker reports Failed and deregisters (FR-021, FR-028). | C-17 |
| CT-04 | md-bench | Rust CLI (reqwest, tokio); Python notebooks only for plots | Generates reproducible workloads and measures client-side latency and throughput. | HTTP/1.1 + SSE (as a client of IF-001) | Records failed requests with their error code; never retries silently. | C-19 |

## Summary

| ID | Name | Container | Kind | Module | Status |
|---|---|---|---|---|---|
| C-01 | Gateway | CT-01 | component | md-frontend::http | planned |
| C-02 | RequestValidator | CT-01 | component | md-frontend::validate | planned |
| C-03 | Preprocessor | CT-01 | component | md-frontend::preprocess | planned |
| C-04 | RequestManager | CT-01 | component | md-frontend::lifecycle | planned |
| C-05 | Router | CT-01 | component | md-frontend::router | planned |
| C-06 | WorkerRegistry | CT-01 | component | md-frontend::registry | planned |
| C-07 | KvIndexer | CT-01 | component | md-frontend::kv_index | planned |
| C-08 | PrefillRouter | CT-01 | component | md-frontend::disagg | planned |
| C-09 | ControlServer | CT-01 | component | md-frontend::control | planned |
| C-10 | RequestPlaneClient | CT-01 | component | md-frontend::egress | planned |
| C-11 | WorkerServer | CT-02 | component | md-worker::ingress | planned |
| C-12 | AdmissionScheduler | CT-02 | component | md-worker::admission | planned |
| C-13 | EngineAdapter | CT-02 | component | md-worker::engine (trait Engine) | planned |
| C-14 | MockEngine | CT-02 | component | md-worker::mock | planned |
| C-15 | WorkerAgent | CT-02 | component | md-worker::agent | planned |
| C-16 | KvTransferService | CT-02 | component | md-worker::kv_transfer | planned |
| C-17 | VllmSidecar | CT-03 | component | python/md_engine_vllm | planned |
| C-18 | Metrics | CT-01 | library | md-metrics | planned |
| C-19 | BenchClient | CT-04 | component | md-bench | planned |
| C-20 | WireProtocol | CT-01 | library | md-protocol | planned |
| C-21 | Config | CT-01 | library | md-config | planned |
| X-CLIENT | Client | - | external | - | external |
| X-GPU | GPU | - | external | - | external |
| X-MODEL | Model Storage | - | external | - | external |
| X-PROM | Prometheus | - | external | - | external |

## C-01 Gateway

**Container:** CT-01 &nbsp; **Module:** `md-frontend::http` &nbsp; **Kind:** component

**Purpose.** Public HTTP API. Turns an HTTP request into an internal request and turns the token stream back into SSE or JSON.

**Responsibilities**

- Serve POST /v1/completions (stream and non-stream)
- Serve /health, /ready, /v1/models, /status
- Assign request_id and arrival time
- Map internal errors to HTTP status codes
- Detect client disconnect and cancel the request

| Aspect | Value |
|---|---|
| Internal modules | routes.rs, sse.rs, errors.rs |
| Public interfaces | IF-001, IF-002, IF-030 |
| Incoming interfaces | IF-001 Completions API, IF-002 Health, readiness, models, status, IF-030 Benchmark traffic |
| Outgoing interfaces | IF-003 validate, IF-004 preprocess, IF-005 submit, IF-028 record metrics, IF-031 load config |
| Dependencies | C-02 RequestValidator, C-03 Preprocessor, C-04 RequestManager, C-18 Metrics |
| Data owned | DM-01 CompletionRequest |
| Data accessed | DM-02 PreprocessedRequest, DM-11 ResponseFrame / TokenChunk, DM-19 ErrorInfo |
| Events produced | request.received, request.cancelled_by_client |
| Events consumed | - |
| Functional requirements | FR-001, FR-003, FR-004, FR-005, FR-007, FR-010, FR-017, FR-027, FR-039, FR-045, FR-047 |
| Non-functional requirements | NFR-002, NFR-007, NFR-016, NFR-022 |
| Tests | TS-001, TS-003, TS-004, TS-006, TS-019, TS-027 |
| Error behavior | Validation errors -> 400; admission rejection -> 429; no worker -> 503; deadline -> 504; internal -> 500. After SSE headers are sent, errors are delivered as a final SSE error event, never as a status code change. |
| Performance | Must not buffer tokens; each token frame is flushed as one SSE event. |
| Testing strategy | HTTP integration tests with a stub RequestManager; SSE framing golden tests. |
| Future extensions | OpenAI /v1/chat/completions once a chat template is added. |
| NVIDIA Dynamo equivalent | Dynamo frontend HTTP service (lib/llm/src/http/service/openai.rs, launched by components/src/dynamo/frontend/main.py) |

## C-02 RequestValidator

**Container:** CT-01 &nbsp; **Module:** `md-frontend::validate` &nbsp; **Kind:** component

**Purpose.** Rejects malformed or oversized requests before they consume any shared resource.

**Responsibilities**

- Schema and type checks
- Bounds: prompt length, max_tokens, temperature, timeout_ms
- Model name check against served model

| Aspect | Value |
|---|---|
| Internal modules | validate.rs |
| Public interfaces | IF-003 |
| Incoming interfaces | IF-003 validate |
| Outgoing interfaces | - |
| Dependencies | C-21 Config |
| Data owned | - |
| Data accessed | DM-01 CompletionRequest, DM-19 ErrorInfo |
| Events produced | request.rejected_invalid |
| Events consumed | - |
| Functional requirements | FR-002 |
| Non-functional requirements | NFR-021 |
| Tests | TS-002 |
| Error behavior | Pure function. Returns every violation in one ValidationError; never panics. |
| Performance | O(prompt length). No allocation beyond the error list. |
| Testing strategy | Table-driven unit tests, one row per rule in NFR-021. |
| Future extensions | Per-tenant limits. |
| NVIDIA Dynamo equivalent | Request validation inside the Dynamo frontend/preprocessor (lib/llm/src/preprocessor.rs) |

## C-03 Preprocessor

**Container:** CT-01 &nbsp; **Module:** `md-frontend::preprocess` &nbsp; **Kind:** component

**Purpose.** Tokenizes the prompt and computes chained KV block hashes so the router can reason about cache reuse.

**Responsibilities**

- Load tokenizer (HF tokenizer.json, or byte tokenizer in mock mode)
- Prompt -> token_ids
- token_ids -> block_hashes (block_size from config)
- Detokenize output token ids for the response

| Aspect | Value |
|---|---|
| Internal modules | tokenizer.rs, block_hash.rs |
| Public interfaces | IF-004 |
| Incoming interfaces | IF-004 preprocess |
| Outgoing interfaces | IF-036 tokenizer load |
| Dependencies | C-21 Config, X-MODEL Model Storage |
| Data owned | - |
| Data accessed | DM-02 PreprocessedRequest |
| Events produced | - |
| Events consumed | - |
| Functional requirements | FR-004, FR-006, FR-030 |
| Non-functional requirements | - |
| Tests | TS-005, TS-036 |
| Error behavior | Tokenizer load failure aborts startup. Per-request tokenization errors -> 400. |
| Performance | Tokenization is CPU work on the request path; run on tokio::task::spawn_blocking if it exceeds ~100 us (measure first). |
| Testing strategy | Unit tests: block hash chaining, partial last block excluded, same prefix -> same hashes. |
| Future extensions | Chat templates; multimodal hashing. |
| NVIDIA Dynamo equivalent | OpenAIPreprocessor (lib/llm/src/preprocessor.rs) and the block hash contract in lib/kv-hashing/src/routing.rs |

## C-04 RequestManager

**Container:** CT-01 &nbsp; **Module:** `md-frontend::lifecycle` &nbsp; **Kind:** component

**Purpose.** Owns every request from admission to a terminal state. The only component allowed to change a RequestRecord's state.

**Responsibilities**

- Global admission (max in-flight)
- Create and track RequestRecord + state machine
- Ask the Router for a worker, dispatch through the RequestPlaneClient
- Enforce deadline, propagate cancellation
- Retry/migrate on worker failure (RULE-007)
- Emit per-request timing record

| Aspect | Value |
|---|---|
| Internal modules | record.rs, state.rs, dispatch.rs, retry.rs |
| Public interfaces | IF-005 |
| Incoming interfaces | IF-005 submit, IF-032 worker removed -> in-flight requests |
| Outgoing interfaces | IF-006 route, IF-009 generate (egress), IF-023 prefill, IF-028 record metrics |
| Dependencies | C-05 Router, C-08 PrefillRouter, C-10 RequestPlaneClient, C-18 Metrics |
| Data owned | DM-03 RequestRecord, DM-04 RequestState, DM-17 MetricsRecord (RequestTiming) |
| Data accessed | DM-02 PreprocessedRequest, DM-09 RoutingDecision, DM-10 GenerateRequest, DM-11 ResponseFrame / TokenChunk, DM-19 ErrorInfo |
| Events produced | request.state_changed, request.completed, request.failed, request.retried |
| Events consumed | worker.removed (IF-032), client.disconnected (via CancellationToken) |
| Functional requirements | FR-008, FR-009, FR-010, FR-011, FR-012, FR-023, FR-027, FR-039, FR-045, FR-046 |
| Non-functional requirements | NFR-002, NFR-004, NFR-007, NFR-009, NFR-012, NFR-016 |
| Tests | TS-001, TS-007, TS-009, TS-023, TS-026, TS-031, TS-032, TS-034, TS-045 |
| Error behavior | Every exit path drives the record to exactly one terminal state (RULE-010). Uses tokio::select! over token stream, cancellation token and deadline sleep. |
| Performance | One tokio task per in-flight request. Records kept in a DashMap keyed by request_id. |
| Testing strategy | State machine property tests; integration tests with a fake worker that fails at chosen points. |
| Future extensions | Priority classes; request migration across frontends. |
| NVIDIA Dynamo equivalent | Pipeline operators in lib/llm (Migration operator lib/llm/src/migration.rs, RequestGuard in lib/llm/src/kv_router) plus AsyncEngineContext (lib/runtime/src/pipeline/context.rs) |

## C-05 Router

**Container:** CT-01 &nbsp; **Module:** `md-frontend::router` &nbsp; **Kind:** component

**Purpose.** Chooses one worker for a request under a policy. Selects only; never dispatches.

**Responsibilities**

- Filter eligible workers (Ready, role, not inhibited)
- Policies: round_robin, least_loaded, kv_aware
- Local inhibition of workers that just failed
- Book optimistic load on the chosen worker until the next heartbeat

| Aspect | Value |
|---|---|
| Internal modules | policy.rs (trait RoutingPolicy), round_robin.rs, least_loaded.rs, kv_aware.rs, inhibit.rs |
| Public interfaces | IF-006, IF-024 |
| Incoming interfaces | IF-006 route, IF-024 route (prefill pool) |
| Outgoing interfaces | IF-007 registry snapshot, IF-008 find_matches, IF-028 record metrics |
| Dependencies | C-06 WorkerRegistry, C-07 KvIndexer |
| Data owned | DM-09 RoutingDecision |
| Data accessed | DM-06 WorkerRecord, DM-08 LoadReport, DM-15 OverlapScores |
| Events produced | route.decided |
| Events consumed | - |
| Functional requirements | FR-012, FR-013, FR-014, FR-015, FR-016, FR-017, FR-018, FR-040, FR-041 |
| Non-functional requirements | NFR-001, NFR-003, NFR-006, NFR-012 |
| Tests | TS-015, TS-016, TS-017, TS-018, TS-019, TS-020, TS-030, TS-031, TS-047 |
| Error behavior | No eligible worker -> RouteError::NoWorkers (503). All eligible workers report full -> RouteError::AllBusy (429). |
| Performance | Decision must be O(workers + prompt blocks). Measured as NFR-001. |
| Testing strategy | Pure unit tests over synthetic registry snapshots and overlap scores; determinism with seeded RNG. |
| Future extensions | Session affinity; LoRA-aware routing; softmax temperature sampling. |
| NVIDIA Dynamo equivalent | PushRouter + RouterMode (lib/runtime/src/pipeline/network/egress/push_router.rs) and KvRouter/RoutingHost (lib/llm/src/kv_router/routing_host.rs, lib/router/scheduler/src/selector/reference.rs) |

## C-06 WorkerRegistry

**Container:** CT-01 &nbsp; **Module:** `md-frontend::registry` &nbsp; **Kind:** component

**Purpose.** Source of truth for which workers exist, their state, address, role and latest load.

**Responsibilities**

- Apply Register/Heartbeat/Draining/Deregister events
- Lease expiry (heartbeat TTL)
- Expose read snapshots to the Router
- Notify RequestManager and KvIndexer when a worker is removed

| Aspect | Value |
|---|---|
| Internal modules | registry.rs, lease.rs |
| Public interfaces | IF-007, IF-017 |
| Incoming interfaces | IF-007 registry snapshot, IF-017 registry apply |
| Outgoing interfaces | IF-021 remove_worker (index), IF-028 record metrics, IF-032 worker removed -> in-flight requests |
| Dependencies | C-07 KvIndexer, C-04 RequestManager |
| Data owned | DM-06 WorkerRecord, DM-07 WorkerState |
| Data accessed | DM-05 WorkerRegistration, DM-08 LoadReport |
| Events produced | worker.added, worker.state_changed, worker.removed |
| Events consumed | control frames via IF-017 |
| Functional requirements | FR-007, FR-013, FR-019, FR-020, FR-022, FR-023, FR-033, FR-047 |
| Non-functional requirements | NFR-006, NFR-008 |
| Tests | TS-006, TS-012, TS-013, TS-030, TS-032, TS-035, TS-038 |
| Error behavior | Duplicate worker_id with a different address: reject the newcomer (first-wins, like Dynamo frontend discovery admission). |
| Performance | Arc<RwLock<..>> snapshot copied per route; or arc-swap if contention shows up in NFR-001. |
| Testing strategy | Unit tests for lease expiry with tokio::time::pause(). |
| Future extensions | Replace with etcd-backed discovery for multiple frontends. |
| NVIDIA Dynamo equivalent | Discovery trait and DiscoveryEvent (lib/runtime/src/discovery/mod.rs), Instance (lib/runtime/src/component.rs) |

## C-07 KvIndexer

**Container:** CT-01 &nbsp; **Module:** `md-frontend::kv_index` &nbsp; **Kind:** component

**Purpose.** Global, approximate view of which worker holds which KV blocks, built only from KV events.

**Responsibilities**

- Apply Stored/Removed/Cleared events per worker
- find_matches(block_hashes) -> per-worker prefix overlap
- Drop all state of a removed worker

| Aspect | Value |
|---|---|
| Internal modules | index.rs (prefix trie keyed by chained block hash) |
| Public interfaces | IF-008, IF-020, IF-021 |
| Incoming interfaces | IF-008 find_matches, IF-020 apply_event, IF-021 remove_worker (index) |
| Outgoing interfaces | IF-028 record metrics |
| Dependencies | - |
| Data owned | DM-15 OverlapScores |
| Data accessed | DM-13 KvEvent |
| Events produced | - |
| Events consumed | kv events (IF-020), worker.removed (IF-021) |
| Functional requirements | FR-016, FR-023, FR-032, FR-033 |
| Non-functional requirements | NFR-001 |
| Tests | TS-038, TS-047 |
| Error behavior | Advisory only (RULE-008/009). A gap in event_id sequence logs a warning and marks the worker's index as stale until the next Cleared. |
| Performance | Single owner task fed by an mpsc channel (actor), like Dynamo's KvIndexer; lookups via request/response channel. |
| Testing strategy | Unit tests on the trie; replay tests from recorded event logs. |
| Future extensions | Concurrent radix tree; TTL pruning; lower tiers (host/disk). |
| NVIDIA Dynamo equivalent | KvIndexer / RadixTree (lib/router/kv-indexer/src/kv_indexer.rs, radix_tree.rs; overview in lib/router/kv-indexer/src/README.md) |

## C-08 PrefillRouter

**Container:** CT-01 &nbsp; **Module:** `md-frontend::disagg` &nbsp; **Kind:** component

**Purpose.** Runs the prefill hop for disaggregated serving and hands the KV handle to the decode request.

**Responsibilities**

- Decide local vs remote prefill (static threshold in v1)
- Route the prefill copy (max_tokens=1) to the prefill pool
- Attach the KvHandle to the decode request
- Fallback to aggregated execution when prefill fails

| Aspect | Value |
|---|---|
| Internal modules | prefill_router.rs |
| Public interfaces | IF-023 |
| Incoming interfaces | IF-023 prefill |
| Outgoing interfaces | IF-024 route (prefill pool), IF-025 prefill hop dispatch |
| Dependencies | C-05 Router, C-10 RequestPlaneClient |
| Data owned | - |
| Data accessed | DM-02 PreprocessedRequest, DM-16 KvHandle (KvTransfer) |
| Events produced | prefill.completed, prefill.failed |
| Events consumed | - |
| Functional requirements | FR-041, FR-043 |
| Non-functional requirements | - |
| Tests | TS-044 |
| Error behavior | Prefill failure or timeout -> decode worker performs local prefill (FR-043). Cancellation of the client does not cancel a prefill whose KV is already being pulled; the handle TTL frees it (RULE-013). |
| Performance | Adds one request-plane round trip; measured in EXP-07. |
| Testing strategy | Integration test with one prefill and one decode mock worker; fault injection on the prefill worker. |
| Future extensions | Conditional disaggregation driven by load; background prefill with bootstrap. |
| NVIDIA Dynamo equivalent | PrefillRouter operator (lib/llm/src/kv_router/prefill_router/, described in lib/llm/src/kv_router/README.md) |

## C-09 ControlServer

**Container:** CT-01 &nbsp; **Module:** `md-frontend::control` &nbsp; **Kind:** component

**Purpose.** TCP server that workers dial. Carries registration, heartbeats and KV events (control + event planes share one connection in v1).

**Responsibilities**

- Accept worker connections
- Version handshake
- Decode frames and forward to WorkerRegistry and KvIndexer
- Treat connection loss as worker failure

| Aspect | Value |
|---|---|
| Internal modules | control_server.rs |
| Public interfaces | IF-016, IF-019 |
| Incoming interfaces | IF-016 Control plane: register / heartbeat / drain, IF-019 Event plane: KV events to frontend |
| Outgoing interfaces | IF-017 registry apply, IF-020 apply_event |
| Dependencies | C-06 WorkerRegistry, C-07 KvIndexer, C-20 WireProtocol |
| Data owned | - |
| Data accessed | DM-05 WorkerRegistration, DM-08 LoadReport, DM-13 KvEvent, DM-18 Frame |
| Events produced | worker.connection_lost |
| Events consumed | - |
| Functional requirements | FR-019, FR-023, FR-031, FR-032 |
| Non-functional requirements | NFR-008, NFR-022 |
| Tests | TS-012, TS-032, TS-033, TS-038 |
| Error behavior | Malformed frame -> close connection (worker reconnects with backoff). Connection loss -> Registry marks worker Unavailable immediately. |
| Performance | One task per worker connection; KV events forwarded through a bounded channel (drop oldest + mark stale if full). |
| Testing strategy | Contract tests with recorded frames; fuzz the frame decoder. |
| Future extensions | Split event plane onto its own pub/sub transport (ZMQ) as Dynamo does. |
| NVIDIA Dynamo equivalent | Discovery plane (etcd/Kubernetes) plus event plane (ZMQ/NATS) - see docs/fern/pages/developer-guide/knowledge-base/concepts/system-architecture/architecture.md |

## C-10 RequestPlaneClient

**Container:** CT-01 &nbsp; **Module:** `md-frontend::egress` &nbsp; **Kind:** component

**Purpose.** Opens a request-plane connection to the chosen worker, sends the request and yields response frames as a stream.

**Responsibilities**

- Connect with timeout
- Write Generate frame, read Token/Done/Error frames
- Send Cancel frame or close socket on cancellation
- Classify transport errors (CannotConnect, Disconnected, StreamIncomplete)

| Aspect | Value |
|---|---|
| Internal modules | client.rs |
| Public interfaces | IF-009, IF-010 |
| Incoming interfaces | IF-009 generate (egress), IF-025 prefill hop dispatch |
| Outgoing interfaces | IF-010 Request plane wire protocol |
| Dependencies | C-20 WireProtocol |
| Data owned | - |
| Data accessed | DM-10 GenerateRequest, DM-11 ResponseFrame / TokenChunk, DM-18 Frame, DM-19 ErrorInfo |
| Events produced | - |
| Events consumed | - |
| Functional requirements | FR-010, FR-012, FR-027, FR-041 |
| Non-functional requirements | NFR-002 |
| Tests | TS-011, TS-027, TS-032 |
| Error behavior | Returns typed TransportError. Never retries itself; retry policy belongs to RequestManager. |
| Performance | v1: one TCP connection per request (simple, cancellation = close). Connection pooling is a later optimization measured against NFR-002. |
| Testing strategy | Contract tests against WorkerServer; fault injection (drop after N frames). |
| Future extensions | Pooled multiplexed connections; msgpack codec. |
| NVIDIA Dynamo equivalent | TCP request plane client (lib/runtime/src/pipeline/network/egress/tcp_client.rs) and TwoPartCodec (lib/runtime/src/pipeline/network/codec/two_part.rs) |

## C-11 WorkerServer

**Container:** CT-02 &nbsp; **Module:** `md-worker::ingress` &nbsp; **Kind:** component

**Purpose.** Request-plane endpoint of a worker. Accepts a request, hands it to admission, streams engine output back.

**Responsibilities**

- Accept request-plane connections
- Decode Generate frame, check role and version
- Enqueue into AdmissionScheduler
- Forward output as Token/Done/Error frames
- Translate Cancel frame or socket close into cancellation

| Aspect | Value |
|---|---|
| Internal modules | server.rs |
| Public interfaces | IF-010 |
| Incoming interfaces | IF-010 Request plane wire protocol |
| Outgoing interfaces | IF-011 enqueue, IF-028 record metrics |
| Dependencies | C-12 AdmissionScheduler, C-20 WireProtocol |
| Data owned | - |
| Data accessed | DM-10 GenerateRequest, DM-11 ResponseFrame / TokenChunk, DM-12 WorkItem (QueueEntry), DM-18 Frame |
| Events produced | worker.request_accepted, worker.request_cancelled |
| Events consumed | - |
| Functional requirements | FR-009, FR-010, FR-027, FR-028, FR-035, FR-040, FR-045 |
| Non-functional requirements | NFR-002, NFR-016, NFR-022 |
| Tests | TS-011, TS-022, TS-026, TS-027, TS-028 |
| Error behavior | Queue full -> Error{code: overloaded, retryable: true} before any token. Draining -> Error{code: worker_unavailable, retryable: true}. |
| Performance | Writes frames through a bounded mpsc so a slow frontend applies backpressure to the engine stream. |
| Testing strategy | Contract tests (same frames as C-10). |
| Future extensions | Multiplexed streams. |
| NVIDIA Dynamo equivalent | Ingress push handler (lib/runtime/src/pipeline/network/ingress/push_handler.rs) and TCP server (lib/runtime/src/pipeline/network/tcp/server.rs) |

## C-12 AdmissionScheduler

**Container:** CT-02 &nbsp; **Module:** `md-worker::admission` &nbsp; **Kind:** component

**Purpose.** Mini Dynamo's worker-side admission control: bounded waiting queue and in-flight limit in front of the engine. (Continuous batching itself is the engine's job.)

**Responsibilities**

- Bounded FCFS waiting queue
- Max in-flight requests and KV-capacity check
- Drop cancelled or expired items without running them
- Expose load snapshot
- Stop admitting when draining

| Aspect | Value |
|---|---|
| Internal modules | queue.rs, admission.rs |
| Public interfaces | IF-011, IF-034 |
| Incoming interfaces | IF-011 enqueue, IF-034 load snapshot / drain |
| Outgoing interfaces | IF-012 Engine trait, IF-028 record metrics |
| Dependencies | C-13 EngineAdapter |
| Data owned | DM-12 WorkItem (QueueEntry) |
| Data accessed | DM-08 LoadReport |
| Events produced | queue.enqueued, queue.rejected, queue.dispatched |
| Events consumed | drain (IF-034) |
| Functional requirements | FR-009, FR-010, FR-022, FR-024, FR-035, FR-036, FR-037, FR-038 |
| Non-functional requirements | NFR-004, NFR-012 |
| Tests | TS-009, TS-021, TS-022, TS-023, TS-024, TS-026, TS-029, TS-031 |
| Error behavior | Full queue -> Rejected::Overloaded. Item cancelled while queued -> removed, Error{code: cancelled}. |
| Performance | Queue operations O(1). Queue wait time is a first-class metric (NFR-004). |
| Testing strategy | Unit tests with a fake engine; saturation tests (TS-036). |
| Future extensions | Priority queues; SLO-aware admission. |
| NVIDIA Dynamo equivalent | Dynamo admission is split between the frontend router queue (lib/router/admission/src/queue.rs) and the engine's own scheduler; workers report busy state (request-rejection-architecture.md) |

## C-13 EngineAdapter

**Container:** CT-02 &nbsp; **Module:** `md-worker::engine (trait Engine)` &nbsp; **Kind:** component

**Purpose.** The seam between Mini Dynamo orchestration and an inference engine. One trait, two implementations: MockEngine (in-process) and RemoteVllmEngine (HTTP to the sidecar).

**Responsibilities**

- generate(EngineRequest, CancellationToken) -> stream of EngineOutput
- abort on cancellation
- health_probe()
- kv_events() stream
- capacity() (KV blocks total/free)

| Aspect | Value |
|---|---|
| Internal modules | engine.rs (trait), remote_vllm.rs |
| Public interfaces | IF-012, IF-035 |
| Incoming interfaces | IF-012 Engine trait, IF-022 Sidecar KV event relay, IF-035 engine health probe |
| Outgoing interfaces | IF-013 Sidecar generate API, IF-018 engine KV events |
| Dependencies | C-14 MockEngine, C-17 VllmSidecar |
| Data owned | - |
| Data accessed | DM-11 ResponseFrame / TokenChunk, DM-13 KvEvent |
| Events produced | kv events (IF-018) |
| Events consumed | - |
| Functional requirements | FR-010, FR-021, FR-024, FR-025, FR-026, FR-027, FR-028, FR-029, FR-031, FR-034, FR-036 |
| Non-functional requirements | - |
| Tests | TS-008, TS-014, TS-028, TS-040, TS-042, TS-043, TS-052 |
| Error behavior | Engine errors become EngineOutput::Error with code engine_error \| oom \| engine_dead. |
| Performance | Must not add buffering; forwards each engine step immediately. |
| Testing strategy | Shared trait conformance test suite run against both implementations (TS-024). |
| Future extensions | SGLang adapter. |
| NVIDIA Dynamo equivalent | Backend worker handlers (components/src/dynamo/vllm/handlers.py) and engine sidecars (lib/sidecar) |

## C-14 MockEngine

**Container:** CT-02 &nbsp; **Module:** `md-worker::mock` &nbsp; **Kind:** component

**Purpose.** Deterministic simulated engine. Models continuous batching, prefill vs decode cost, and a paged KV cache with prefix reuse and LRU eviction, so distributed behavior can be studied without a GPU.

**Responsibilities**

- Step loop: batch prefill + decode per step
- Latency model: step_time = a*prefill_tokens + b*batch_size + c
- Paged KV block manager with ref counts and LRU
- Emit Stored/Removed KV events
- Simulate OOM when blocks run out

| Aspect | Value |
|---|---|
| Internal modules | step_loop.rs, kv_blocks.rs, latency_model.rs |
| Public interfaces | IF-012 (implements), IF-027 |
| Incoming interfaces | - |
| Outgoing interfaces | IF-027 fetch KV for decode, IF-028 record metrics |
| Dependencies | C-16 KvTransferService |
| Data owned | DM-14 KvBlockMeta |
| Data accessed | DM-13 KvEvent, DM-16 KvHandle (KvTransfer) |
| Events produced | kv.stored, kv.removed |
| Events consumed | - |
| Functional requirements | FR-025, FR-029, FR-030, FR-031, FR-034, FR-042, FR-043 |
| Non-functional requirements | NFR-012, NFR-018, NFR-024 |
| Tests | TS-008, TS-009, TS-025, TS-027, TS-031, TS-037, TS-039, TS-044 |
| Error behavior | Out of KV blocks -> preempt newest running request (re-queue) like vLLM recompute, or fail with oom if it cannot fit alone. |
| Performance | Uses tokio::time so tests can run with paused virtual time. |
| Testing strategy | Unit tests on latency model and block manager; golden traces with fixed seed (NFR-024). |
| Future extensions | Calibrate a, b, c from real vLLM measurements (EXP-03). |
| NVIDIA Dynamo equivalent | Dynamo mocker (lib/mocker, components/src/dynamo/mocker) |

## C-15 WorkerAgent

**Container:** CT-02 &nbsp; **Module:** `md-worker::agent` &nbsp; **Kind:** component

**Purpose.** Owns the worker's lifecycle and its control connection to the frontend.

**Responsibilities**

- Startup: load config, start engine, health probe
- Register and reconnect with backoff
- Periodic heartbeat with load snapshot
- Forward KV events
- SIGTERM: send Draining, stop admission, wait grace period, deregister, exit

| Aspect | Value |
|---|---|
| Internal modules | agent.rs, lifecycle.rs, signals.rs |
| Public interfaces | - |
| Incoming interfaces | IF-018 engine KV events |
| Outgoing interfaces | IF-016 Control plane: register / heartbeat / drain, IF-019 Event plane: KV events to frontend, IF-028 record metrics, IF-031 load config, IF-034 load snapshot / drain, IF-035 engine health probe |
| Dependencies | C-09 ControlServer, C-12 AdmissionScheduler, C-13 EngineAdapter, C-21 Config |
| Data owned | DM-05 WorkerRegistration |
| Data accessed | DM-07 WorkerState, DM-08 LoadReport, DM-13 KvEvent |
| Events produced | worker.state_changed |
| Events consumed | SIGTERM/SIGINT, kv events (IF-018) |
| Functional requirements | FR-019, FR-020, FR-021, FR-022, FR-028, FR-031, FR-038, FR-040, FR-045 |
| Non-functional requirements | NFR-010, NFR-011, NFR-019 |
| Tests | TS-012, TS-014, TS-021, TS-028, TS-029, TS-033, TS-052 |
| Error behavior | Lost control connection: keep serving in-flight requests, reconnect with exponential backoff and re-register (NFR-011). |
| Performance | Heartbeat interval default 1 s; lease TTL 3 s. |
| Testing strategy | Lifecycle integration tests; signal handling test. |
| Future extensions | Planner-driven scale up/down. |
| NVIDIA Dynamo equivalent | Worker main + register_model + graceful shutdown (components/src/dynamo/vllm/main.py, components/src/dynamo/common/utils/graceful_shutdown.py) |

## C-16 KvTransferService

**Container:** CT-02 &nbsp; **Module:** `md-worker::kv_transfer` &nbsp; **Kind:** component

**Purpose.** Moves KV blocks from a prefill worker to a decode worker (disaggregated serving).

**Responsibilities**

- Prefill side: hold blocks under a transfer_id until pulled or expired
- Decode side: pull blocks by transfer_id
- Release on ack or TTL

| Aspect | Value |
|---|---|
| Internal modules | server.rs, client.rs, staging.rs |
| Public interfaces | IF-026, IF-027 |
| Incoming interfaces | IF-026 KV pull protocol, IF-027 fetch KV for decode |
| Outgoing interfaces | IF-026 KV pull protocol, IF-028 record metrics |
| Dependencies | C-20 WireProtocol |
| Data owned | DM-16 KvHandle (KvTransfer) |
| Data accessed | DM-14 KvBlockMeta |
| Events produced | kv_transfer.completed, kv_transfer.failed |
| Events consumed | - |
| Functional requirements | FR-042, FR-043 |
| Non-functional requirements | NFR-005 |
| Tests | TS-044 |
| Error behavior | Pull failure -> decode falls back to local prefill (FR-043). Staged blocks freed by TTL if never pulled. |
| Performance | Mock mode sends real bytes sized like real KV (num_layers*2*kv_heads*head_dim*dtype_bytes per token) so transfer cost is measured, not assumed. |
| Testing strategy | Integration test with two worker processes; kill prefill mid-transfer. |
| Future extensions | Real GPU-to-GPU transfer via vLLM KV connector / NIXL (study only in v1). |
| NVIDIA Dynamo equivalent | NIXL-based KV transfer coordinated through disaggregated_params (docs/fern/pages/developer-guide/knowledge-base/concepts/system-architecture/disaggregated-serving.md) |

## C-17 VllmSidecar

**Container:** CT-03 &nbsp; **Module:** `python/md_engine_vllm` &nbsp; **Kind:** component

**Purpose.** Runs vLLM's AsyncLLM on one GPU and exposes a tiny token-in/token-out streaming API.

**Responsibilities**

- Load model
- POST /generate streams token ids
- POST /abort/{id}
- GET /health (1-token canary)
- GET /kv_events relays vLLM KV events

| Aspect | Value |
|---|---|
| Internal modules | server.py, kv_events.py |
| Public interfaces | IF-013, IF-022 |
| Incoming interfaces | IF-013 Sidecar generate API |
| Outgoing interfaces | IF-014 vLLM AsyncLLM API, IF-022 Sidecar KV event relay, IF-037 weights load |
| Dependencies | X-GPU GPU, X-MODEL Model Storage |
| Data owned | - |
| Data accessed | DM-13 KvEvent |
| Events produced | kv events |
| Events consumed | - |
| Functional requirements | FR-026, FR-029, FR-031 |
| Non-functional requirements | NFR-019 |
| Tests | TS-040, TS-041, TS-042, TS-043 |
| Error behavior | CUDA OOM or engine dead -> stream error line then health fails. |
| Performance | Loopback HTTP adds sub-millisecond overhead; measured in EXP-02 against direct vLLM. |
| Testing strategy | GPU tests (TS-040..TS-043), skipped when no GPU. |
| Future extensions | SGLang sidecar. |
| NVIDIA Dynamo equivalent | components/src/dynamo/vllm (main.py, handlers.py, publisher.py) |

## C-18 Metrics

**Container:** CT-01 &nbsp; **Module:** `md-metrics` &nbsp; **Kind:** library

**Purpose.** Prometheus registry and metric names shared by frontend and worker.

**Responsibilities**

- Counters, gauges, histograms
- Serve /metrics
- Metric naming convention md_<component>_<name>

| Aspect | Value |
|---|---|
| Internal modules | lib.rs, names.rs |
| Public interfaces | IF-028, IF-029 |
| Incoming interfaces | IF-028 record metrics, IF-029 /metrics scrape |
| Outgoing interfaces | - |
| Dependencies | - |
| Data owned | - |
| Data accessed | DM-17 MetricsRecord (RequestTiming) |
| Events produced | - |
| Events consumed | - |
| Functional requirements | FR-044, FR-046 |
| Non-functional requirements | NFR-017 |
| Tests | TS-045, TS-046 |
| Error behavior | Metric registration failure aborts startup (programming error). |
| Performance | Atomic increments only on the hot path. |
| Testing strategy | Snapshot test of /metrics names against the catalog in docs/03-architecture.md. |
| Future extensions | OpenTelemetry traces. |
| NVIDIA Dynamo equivalent | lib/runtime/src/metrics.rs and docs/fern/pages/developer-guide/knowledge-base/concepts/observability-architecture.md |

## C-19 BenchClient

**Container:** CT-04 &nbsp; **Module:** `md-bench` &nbsp; **Kind:** component

**Purpose.** Reproducible load generator and client-side measurement.

**Responsibilities**

- Workloads from seed: ISL/OSL distributions, shared-prefix ratio
- Closed loop (concurrency) and open loop (Poisson rate)
- Measure TTFT, ITL, E2E, throughput
- Sample GPU utilization
- Export JSON/CSV with run metadata

| Aspect | Value |
|---|---|
| Internal modules | workload.rs, runner.rs, stats.rs, gpu_sampler.rs |
| Public interfaces | - |
| Incoming interfaces | - |
| Outgoing interfaces | IF-030 Benchmark traffic, IF-031 load config |
| Dependencies | C-01 Gateway |
| Data owned | DM-20 BenchResult |
| Data accessed | DM-01 CompletionRequest, DM-11 ResponseFrame / TokenChunk |
| Events produced | - |
| Events consumed | - |
| Functional requirements | FR-048, FR-049, FR-050, FR-051, FR-052 |
| Non-functional requirements | - |
| Tests | TS-048, TS-049, TS-053 |
| Error behavior | Records every failure with status code; run fails if error rate > configured threshold. |
| Performance | Must not be the bottleneck: verify with a no-op stub server (TS-049). |
| Testing strategy | Unit tests for percentile math; seed reproducibility. |
| Future extensions | Trace replay (Mooncake-style traces). |
| NVIDIA Dynamo equivalent | AIPerf (external) and lib/bench in Dynamo |

## C-20 WireProtocol

**Container:** CT-01 &nbsp; **Module:** `md-protocol` &nbsp; **Kind:** library

**Purpose.** Shared types and codec for every internal TCP plane. Both sides compile against the same crate, so a contract change is a compile error, not a runtime surprise.

**Responsibilities**

- Frame envelope {v, type, payload}
- u32 big-endian length prefix, max frame size
- serde types for DM-05, DM-08, DM-10, DM-11, DM-13, DM-16, DM-19

| Aspect | Value |
|---|---|
| Internal modules | frame.rs, codec.rs, messages.rs |
| Public interfaces | IF-010, IF-016, IF-019, IF-026 |
| Incoming interfaces | - |
| Outgoing interfaces | - |
| Dependencies | - |
| Data owned | DM-18 Frame |
| Data accessed | DM-05 WorkerRegistration, DM-08 LoadReport, DM-10 GenerateRequest, DM-11 ResponseFrame / TokenChunk, DM-13 KvEvent, DM-16 KvHandle (KvTransfer), DM-19 ErrorInfo |
| Events produced | - |
| Events consumed | - |
| Functional requirements | FR-030 |
| Non-functional requirements | - |
| Tests | TS-010, TS-036 |
| Error behavior | Oversized or unparsable frame -> CodecError; caller closes the connection. |
| Performance | JSON in v1 for debuggability; msgpack behind a feature flag later. |
| Testing strategy | Round-trip property tests; golden files in schemas/. |
| Future extensions | msgpack codec negotiated at handshake. |
| NVIDIA Dynamo equivalent | TwoPartCodec (lib/runtime/src/pipeline/network/codec/two_part.rs); DYN_REQUEST_PLANE_CODEC json\|msgpack |

## C-21 Config

**Container:** CT-01 &nbsp; **Module:** `md-config` &nbsp; **Kind:** library

**Purpose.** Typed configuration from TOML file + MD_* environment overrides, validated at startup.

**Responsibilities**

- Load and validate
- Defaults documented in one place
- Print effective config at startup

| Aspect | Value |
|---|---|
| Internal modules | lib.rs |
| Public interfaces | IF-031 |
| Incoming interfaces | IF-031 load config |
| Outgoing interfaces | - |
| Dependencies | - |
| Data owned | - |
| Data accessed | - |
| Events produced | - |
| Events consumed | - |
| Functional requirements | - |
| Non-functional requirements | NFR-020, NFR-023 |
| Tests | TS-050, TS-051 |
| Error behavior | Invalid config aborts startup with every problem listed. |
| Performance | Startup only. |
| Testing strategy | Unit tests for overrides and validation. |
| Future extensions | Hot reload of routing policy. |
| NVIDIA Dynamo equivalent | lib/runtime/src/config.rs (DYN_* environment variables) |

