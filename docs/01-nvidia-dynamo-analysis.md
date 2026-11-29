# 01 - NVIDIA Dynamo Analysis

This report is based on reading the NVIDIA Dynamo source and its in-repo documentation, not on a generic idea of an inference server. Every path below was checked against the commit listed here (`tests/architecture` re-checks them when a local checkout is available, see [Reproducing](#reproducing-this-analysis)). Where the report summarizes behavior it cites the file that implements it. Nothing here is copied from Dynamo; it is a description of the design.

<!-- GENERATED:meta -->
| Item | Value |
|---|---|
| Repository | https://github.com/ai-dynamo/dynamo |
| Branch | main |
| Commit | `d48216c0e2349a25b9185c107e826513490b8f8c` (2026-11-28) |
| Version | 1.8.0 (Cargo.toml and pyproject.toml on main) |
| Documentation | https://docs.nvidia.com/dynamo/ (sources in docs/fern/pages of the repo) |
| Date of analysis | 2026-11-29 |
<!-- /GENERATED:meta -->

## 1. What Dynamo is, in one paragraph

Dynamo is a distributed serving layer that sits **above** inference engines (vLLM, SGLang, TensorRT-LLM, TokenSpeed). It does not run model kernels. It owns the parts an engine cannot see on its own: the public HTTP API, tokenization, discovering many engine instances, choosing which instance gets each request (including cache-aware choice), splitting prefill and decode across instances, moving KV cache between them (through NIXL), cancelling and migrating requests, and exposing metrics. The core is Rust (`lib/runtime`, `lib/llm`, `lib/router/*`); engine integrations and orchestration tools are Python (`components/src/dynamo/*`) using PyO3 bindings (`lib/bindings/python`).

## 2. Repository map (the parts that matter for Mini Dynamo)

| Area | Where | Language |
|---|---|---|
| Distributed runtime: discovery, request plane, event plane, health, metrics | `lib/runtime/src` (`discovery/`, `pipeline/network/`, `transports/`, `health_check.rs`, `metrics.rs`) | Rust |
| LLM layer: HTTP service, preprocessor, migration, KV router host, prefill router | `lib/llm/src` (`http/service/`, `preprocessor.rs`, `migration.rs`, `kv_router/`) | Rust |
| Router crates: hashing, events, indexer, scheduler, admission, worker selection | `lib/router/*`, `lib/kv-hashing`, `lib/kv-events` | Rust |
| Simulated engine | `lib/mocker`, `components/src/dynamo/mocker` | Rust + Python |
| Frontend launcher | `components/src/dynamo/frontend/main.py` | Python |
| Engine workers | `components/src/dynamo/vllm`, `sglang`, `trtllm` | Python |
| Planner, profiler, global router | `components/src/dynamo/planner`, `profiler`, `global_router` | Python |
| Deployment | `deploy/` (operator, Helm) | Go/YAML |
| Concept docs | `docs/fern/pages/developer-guide/knowledge-base/concepts/` | Markdown |

Not every subsystem follows one pattern: the request path is Rust end to end on the frontend side, while each engine worker is a Python process that embeds the Rust runtime through bindings and calls the engine's Python API.

## 3. Execution paths

### Workflow A - request submission

1. **Entry point.** `python -m dynamo.frontend` (`components/src/dynamo/frontend/main.py`) starts the Rust HTTP service in `lib/llm/src/http/service/` (`openai.rs` handles the OpenAI routes, default port 8000).
2. **Representation.** The OpenAI body is turned into a preprocessed request by `OpenAIPreprocessor` (`lib/llm/src/preprocessor.rs`): chat template, tokenization, validation. Token ids are computed **in the frontend** so the router can reason about cache reuse; the KV block size comes from the model deployment card (`kv_cache_block_size`).
3. **Pipeline.** `lib/llm/src/kv_router/README.md` documents the operator chain built in `entrypoint/input/common.rs` (`PreprocessedRouting::build_pipeline`): preprocessor -> migration -> detokenizer -> `EncoderRouter` -> `PrefillRouter` -> `RoutingHost`. `RoutingHost` is the terminal engine of the pipeline.
4. **Routing decision.** `RoutingHost` holds a `PushRouter` (`lib/runtime/src/pipeline/network/egress/push_router.rs`) for membership, fault detection and transport, plus a policy: KV (`KvRouter`), builtin (round-robin/random/least-loaded), direct, device-aware.
5. **Serialization and transport.** The request plane defaults to TCP (`DYN_REQUEST_PLANE=tcp`, NATS optional). Frames use `TwoPartCodec` (`lib/runtime/src/pipeline/network/codec/two_part.rs`); the payload codec is json or msgpack, advertised per endpoint (`Instance.request_plane_codec` in `lib/runtime/src/component.rs`).
6. **Worker side.** The ingress handler (`lib/runtime/src/pipeline/network/ingress/push_handler.rs`) hands the request to the engine handler, e.g. `DecodeWorkerHandler.generate` in `components/src/dynamo/vllm/handlers.py`.
7. **Response.** The worker streams responses back over a TCP response stream (`TcpStreamServer`, `lib/runtime/src/pipeline/network/tcp/server.rs`, per-stream bounded channel sized by `StreamOptions::send_buffer_count`), the frontend detokenizes and sends SSE.

**Mini Dynamo implication:** keep the same placement (tokenize in frontend, route on tokens, stream over a framed TCP connection), but implement each stage as a plain function in one crate instead of a generic operator graph.

### Workflow B - request routing and worker discovery

- **Registration and discovery.** The `Discovery` trait (`lib/runtime/src/discovery/mod.rs`) has `register`, `list`, and watch streams producing `DiscoveryEvent::{Added, Removed, Resync, ModelTaintsUpdated}`. Backends: etcd via `KVStoreDiscovery` (leases expire when keep-alives stop), Kubernetes (`kube.rs`), plus `MockDiscovery` for tests.
- **Worker metadata.** `Instance { namespace, component, endpoint, instance_id, transport, device_type, request_plane_codec }` (`lib/runtime/src/component.rs`). `TransportType` is `Nats`, `Tcp` or `Direct`.
- **Policies.** `RouterMode` in `push_router.rs`: `RoundRobin`, `Random`, `KV`, `Direct`, `LeastLoaded`, `DeviceAwareWeighted` (`PowerOfTwoChoices` is kept only for decoding old cards).
- **Load information.** Builtin load modes use in-flight occupancy tracked by the router; KV mode keeps predicted load per worker as **bookings** (`BookingHandle`, `RequestLeaseManager`, `RequestGuard`, documented in `lib/llm/src/kv_router/README.md`) so bursts are spread before any worker reports load.
- **Failures and unavailability.** `generate_with_fault_detection` classifies errors; `is_inhibited` lists the ones that mark a worker down (`CannotConnect`, `Disconnected`, `ConnectionTimeout`, `ResponseTimeout`, `EngineShutdown`, `StreamIncomplete`, `WorkerUnavailable`) and explicitly excludes overload and invalid-request errors. A failed worker is locally inhibited for `DYN_RUNTIME_INHIBITED_DURATION_SECS` (default 5 s) while discovery catches up (architecture.md, "Local Worker Inhibition").
- **Rejection.** When every eligible worker is busy the frontend rejects (HTTP 529), see `request-rejection-architecture.md`.

**Mini Dynamo implication:** a registry with heartbeat leases, three policies, optimistic booking, and the same "which errors mean the worker is down" classification (RULE-011).

### Workflow C - prefill and decode disaggregation

- **Why separate them.** Prefill is compute-bound (whole prompt in one pass); decode is memory-bandwidth-bound (one token per step for many sequences). Running both on one engine makes long prefills stall everyone's decode. Separate pools let each be sized and scheduled for its own bottleneck (`disaggregated-serving.md`).
- **How the request moves.** `PrefillRouter` (`lib/llm/src/kv_router/prefill_router/`) sends a **copy** of the request with `max_tokens = 1` to a prefill worker under its own cancellation context. The prefill worker returns `disaggregated_params` with backend-specific transfer metadata. `into_decode_request` writes the handoff (`bootstrap_info` or `prefill_result`, `prefill_worker_id`, `staged_kv_cleanup = true`) into the decode request, which is then routed by the decode `RoutingHost`.
- **How KV moves.** The decode worker pulls the KV directly from the prefill worker's GPU via NIXL (NVLink, InfiniBand/UCX or PCIe). The metadata differs by engine: vLLM uses block ids, SGLang a bootstrap connection, TensorRT-LLM opaque state (architecture.md, "NIXL").
- **Coordination and failure.** A decode request with `staged_kv_cleanup` still reaches its worker after a client disconnect, because only that worker's transfer-complete path frees the staged blocks; a cleanup budget bounds how long stages keep trying. Prefill activation is `Active`, `Pending` (fail closed, retryable) or `Untargeted` (pass through). Conditional disaggregation previews decode and may bypass remote prefill.

**Mini Dynamo implication:** reproduce the shape (prefill copy with max_tokens=1, a handle returned in the final frame, decode routed with the handle, TTL-based cleanup, fallback to local prefill), and simulate the transfer with real bytes over TCP between mock workers. Real GPU transfer is studied, not built (LIM-T03).

### Workflow D - KV cache management

- **Representation and identity.** `lib/kv-hashing` defines the hash contract shared by engines and router: per-block `LocalBlockHash` (xxh3 over the block's tokens, salted for LoRA/multimodal; `routing.rs::compute_block_hash`) and chained sequence hashes so a block's identity includes its prefix (`lib/router/kv-indexer/src/README.md`, "The Four Block Identifiers").
- **Ownership.** The **engine** owns KV memory and decides placement and eviction. Dynamo only **observes** it: engines publish `KvCacheEventData::{Stored, Removed, Cleared}` (`lib/kv-events/src/event.rs`); in vLLM this is wired by `setup_kv_event_publisher` in `components/src/dynamo/vllm/main.py`.
- **Index.** The router's indexer (`RadixTree`, `ConcurrentRadixTreeCompressed`, `PositionalIndexer` in `lib/router/kv-indexer`) turns events into "which worker holds which prefix". `KvIndexer` is an mpsc-fed single owner around the tree.
- **Routing use.** The reference selector (`lib/router/scheduler/src/selector/reference.rs`) computes per worker `logit = prefill_load_scale * adjusted_prefill_blocks + decode_blocks + active_request_cost_blocks`, where cached overlap reduces the prefill term (with weights for host and disk tiers and an overlap credit that decays under prefill load). The picker (`lib/router/worker-selection/src/reference_picker.rs`) takes the minimum at temperature 0 or samples a softmax over costs otherwise.
- **Eviction and availability.** Eviction is the engine's decision, visible as `Removed`; `Cleared` drops a rank's state. The index is therefore approximate and only ever a hint.

**Mini Dynamo implication:** same split. MockEngine owns (simulated) KV and emits events; the frontend index is advisory (RULE-008, RULE-009). With vLLM, Mini Dynamo never touches KV memory.

### Workflow E - worker lifecycle

1. **Startup.** `worker()` in `components/src/dynamo/vllm/main.py` builds the engine (`setup_vllm_engine`), KV event publisher, metrics, then `register_vllm_model` / `register_model` publishes the model card and endpoint to discovery.
2. **Readiness and health.** Canary health checks run when the worker is idle (`lib/runtime/src/health_check.rs`; payload in `components/src/dynamo/vllm/health_check.py`).
3. **Processing.** Requests arrive on the endpoint; handlers stream engine output.
4. **Shutdown.** `install_signal_handlers` (`components/src/dynamo/common/utils/graceful_shutdown.py`): on SIGTERM/SIGINT unregister from discovery first, wait a grace period (`DYN_GRACEFUL_SHUTDOWN_GRACE_PERIOD_SECS`, default 5 s), drain, then cancel the rest and clean up (`graceful-shutdown-architecture.md`).
5. **Failure and recovery.** Crash -> etcd lease expires / endpoint removed; in-flight requests are retried or **migrated**: the Migration operator (`lib/llm/src/migration.rs`, `request-migration-architecture.md`) keeps generated tokens and re-issues prompt+generated tokens to another worker up to `migration_limit`.

### Workflow F - streaming generation

- **Stream creation.** Each request carries an `AsyncEngineContext` (`lib/runtime/src/pipeline/context.rs`) with `id`, `stop_generating`, `kill`, `is_stopped`, `is_killed`.
- **Token delivery.** Worker -> TCP response stream -> frontend operators (detokenizer) -> SSE. Per-stream channels are bounded, so a slow consumer applies backpressure up the chain.
- **Termination.** A final frame ends the stream; `disconnect.rs` (`lib/llm/src/http/service/disconnect.rs`) owns the SSE connection handle and, on a source error, emits a structured error `data:` frame and `[DONE]` where that route uses it.
- **Cancellation and client disconnect.** The frontend monitors the connection and cancels the request context; linked child contexts on workers are cancelled through a control message or by the TCP connection dropping; the engine must observe `is_stopped()` and abort (`request-cancellation-architecture.md`). Metrics: `dynamo_frontend_model_cancellation_total`, `dynamo_component_cancellation_total`.
- **Error propagation.** Errors become typed `DynamoError`s with an `ErrorClass` that maps to HTTP status (`lib/router/README.md`, `dynamo-error`).

## 4. Component evidence

<!-- GENERATED:research_evidence -->
| Dynamo component | Repository paths (verified) | Key symbols | Responsibility | Communicates via | Why it exists | Mini Dynamo reproduces |
|---|---|---|---|---|---|---|
| Frontend HTTP service | `components/src/dynamo/frontend/main.py`<br>`lib/llm/src/http/service/openai.rs`<br>`lib/llm/src/http/service/disconnect.rs` | openai.rs route handlers, monitor_for_disconnects* (disconnect.rs) | OpenAI-compatible HTTP, SSE, disconnect detection. | Calls the in-process pipeline built in lib/llm/src/entrypoint/input. | Single public entry. | Gateway (C-01) and SSE monitoring. |
| Frontend pipeline | `lib/llm/src/entrypoint/input`<br>`lib/llm/src/kv_router/README.md` | PreprocessedRouting::build_pipeline, preprocessor -> migration -> detokenizer -> EncoderRouter -> PrefillRouter -> RoutingHost | Ordered operators around the routing engine. | In-process async streams. | Separates concerns as composable stages. | RequestManager composes the same stages as plain functions. |
| Preprocessor | `lib/llm/src/preprocessor.rs` | OpenAIPreprocessor, kv_cache_block_size (from model deployment card) | Template, tokenize, validate; compute routing info. | In-process. | Routing needs tokens. | C-03. |
| Discovery | `lib/runtime/src/discovery/mod.rs`<br>`lib/runtime/src/discovery/kv_store.rs`<br>`lib/runtime/src/transports/etcd.rs` | trait Discovery {register, list, watch}, enum DiscoveryEvent {Added, Removed, Resync, ModelTaintsUpdated}, KVStoreDiscovery, MockDiscovery | Worker/endpoint registration and watches; etcd leases remove dead workers. | etcd or Kubernetes API; clients watch for changes. | Membership must be dynamic. | WorkerRegistry + ControlServer with Register/Heartbeat/Deregister and lease TTL. |
| Instance model | `lib/runtime/src/component.rs` | struct Instance {namespace, component, endpoint, instance_id, transport, device_type, request_plane_codec}, enum TransportType {Nats, Tcp, Direct} | What the router knows about a worker endpoint. | Stored in discovery. | Address + codec + identity. | WorkerRegistration (DM-05). |
| PushRouter | `lib/runtime/src/pipeline/network/egress/push_router.rs` | struct PushRouter, enum RouterMode, round_robin/random/least_loaded/direct, generate_with_fault_detection, is_inhibited | Pick an instance, dispatch, detect faults, inhibit failed workers. | Request plane via AddressedRouter/StreamingDispatch. | Generic routing for any endpoint. | Router (C-05) + RequestPlaneClient (C-10) error classification. |
| Request plane transport and codec | `lib/runtime/src/pipeline/network/codec/two_part.rs`<br>`lib/runtime/src/pipeline/network/tcp/server.rs`<br>`lib/runtime/src/pipeline/network/egress/tcp_client.rs`<br>`lib/runtime/src/pipeline/network/ingress/push_handler.rs` | TwoPartCodec, TcpStreamServer, StreamOptions::send_buffer_count | Framed messages over TCP, response streams, bounded per-stream buffers. | TCP between processes. | Low-latency RPC with streaming. | WireProtocol (C-20), WorkerServer (C-11). |
| Cancellation context | `lib/runtime/src/pipeline/context.rs`<br>`docs/fern/pages/developer-guide/knowledge-base/concepts/fault-tolerance/request-cancellation-architecture.md` | AsyncEngineContext: id, stop_generating, kill, is_stopped, is_killed, killed | Per-request lifecycle and cancellation propagation to linked children. | Control message or TCP drop to worker. | Free GPU work when clients leave. | CancellationToken hierarchy request -> attempt. |
| KV router host | `lib/llm/src/kv_router/routing_host.rs`<br>`lib/llm/src/kv_router/README.md` | RoutingHost, KvRouter, RequestGuard, RequestLeaseManager, BookingHandle, SelectionAdmission {Advisory, Query, Lease, Book} | Select + book + dispatch + release. | In-process; dispatch via PushRouter. | Load predicted before workers report it. | Router booking released by Drop guard. |
| KV selection formula | `lib/router/scheduler/src/selector/reference.rs`<br>`lib/router/worker-selection/src/reference_picker.rs`<br>`lib/router/kv-router/src/scheduling/config.rs` | prefill_load_scale, overlap_score_credit, decode_active_request_weight, softmax over costs at temperature | Cost per worker from cached overlap and load. | Pure computation. | Trade cache hits against load. | FR-016 cost function. |
| KV indexer | `lib/router/kv-indexer/src/README.md`<br>`lib/router/kv-indexer/src/radix_tree.rs`<br>`lib/router/kv-indexer/src/kv_indexer.rs` | RadixTree, KvIndexer (mpsc wrapper), LocalBlockHash / sequence hash | Which worker holds which blocks. | Consumes KV events. | Router needs global cache view. | KvIndexer (C-07). |
| KV events and hashing | `lib/kv-events/src/event.rs`<br>`lib/kv-hashing/src/routing.rs` | KvCacheEventData {Stored, Removed, Cleared}, RouterEvent, compute_block_hash (xxh3_64_with_seed) | Wire vocabulary between engines and router. | Event plane (ZMQ/NATS). | Engine owns KV; router only observes. | DM-13, FR-030/031. |
| Prefill router (disagg) | `lib/llm/src/kv_router/prefill_router`<br>`docs/fern/pages/developer-guide/knowledge-base/concepts/system-architecture/disaggregated-serving.md`<br>`docs/fern/pages/developer-guide/knowledge-base/concepts/system-architecture/architecture.md` | PrefillRouter, max_tokens = 1 prefill copy, disaggregated_params, into_decode_request, staged_kv_cleanup | Run prefill on prefill pool, hand transfer metadata to decode. | Request plane to prefill worker; decode worker pulls KV via NIXL. | Isolate compute-bound prefill from memory-bound decode. | PrefillRouter (C-08), KvHandle (DM-16), KvTransferService (C-16). |
| Request migration | `lib/llm/src/migration.rs`<br>`docs/fern/pages/developer-guide/knowledge-base/concepts/fault-tolerance/request-migration-architecture.md` | RetryManager, HasTokenIds, migration_limit | Continue generation on another worker after failure. | Re-dispatch via router. | Hide worker failures. | FR-012 / RULE-007. |
| vLLM backend worker | `components/src/dynamo/vllm/main.py`<br>`components/src/dynamo/vllm/handlers.py`<br>`components/src/dynamo/vllm/publisher.py`<br>`components/src/dynamo/vllm/health_check.py` | worker(), register_vllm_model / register_model, DecodeWorkerHandler.generate, PrefillWorkerHandler.generate, setup_kv_event_publisher, VllmHealthCheckPayload | Wrap vLLM AsyncLLM, register, publish KV events and metrics. | Request plane in; event plane out. | Engine integration without forking the engine. | VllmSidecar (C-17) + WorkerAgent (C-15). |
| Graceful shutdown | `components/src/dynamo/common/utils/graceful_shutdown.py`<br>`docs/fern/pages/developer-guide/knowledge-base/concepts/fault-tolerance/graceful-shutdown-architecture.md` | install_signal_handlers, graceful_shutdown() | Unregister, grace period, drain, cleanup. | Discovery unregister. | Rolling restarts. | FR-022. |
| Mocker | `lib/mocker`<br>`components/src/dynamo/mocker/main.py` | engine.rs, live/, grouped_scheduler | Simulated engine that registers like a real worker. | Same planes as real workers. | Test at scale without GPUs. | MockEngine (C-14). |
| Request rejection | `docs/fern/pages/developer-guide/knowledge-base/concepts/fault-tolerance/request-rejection-architecture.md`<br>`lib/router/admission/src/queue.rs` | busy threshold, HTTP 529 | Shed load when every eligible worker is busy. | Worker load events to frontend. | Bounded latency for accepted requests. | FR-017, FR-035, FR-039 (Mini Dynamo uses 429). |
<!-- /GENERATED:research_evidence -->

## 5. Dynamo vs Mini Dynamo

<!-- GENERATED:dynamo_comparison -->
| NVIDIA Dynamo capability | Actual Dynamo design | Mini Dynamo design | Classification | Reason |
|---|---|---|---|---|
| HTTP frontend (OpenAI API) | Rust HTTP service in lib/llm/src/http/service (openai.rs), launched by `python -m dynamo.frontend`; chat + completions + more | axum Gateway, /v1/completions only | Implement in v1 | Entry point is essential; chat templates add no systems learning. |
| Preprocessing / tokenization in the frontend | OpenAIPreprocessor tokenizes in the frontend (lib/llm/src/preprocessor.rs) so routing sees tokens | Preprocessor component, same placement | Implement in v1 | Required for KV-aware routing. |
| Distributed runtime: Namespace/Component/Endpoint | DistributedRuntime in lib/runtime organizes services as namespace.component.endpoint | Flat: worker_id + role + model | Study, do not implement | Hierarchy matters for multi-model deployments, not for learning routing. |
| Discovery plane | Discovery trait with etcd (leases), Kubernetes, memory and file backends (lib/runtime/src/discovery) | In-memory registry in the frontend fed by worker control connections with heartbeat leases | Implement in v1 | Same lease semantics without operating etcd (ADR-004). |
| Request plane | TCP (default) or NATS; json or msgpack codec advertised by the endpoint (DYN_REQUEST_PLANE, DYN_REQUEST_PLANE_CODEC) | TCP, length-prefixed JSON frames, one connection per request | Implement in v1 | Core learning: framing, streaming, cancellation over a socket (ADR-003). |
| Event plane | ZMQ (default) or NATS pub/sub for KV events and telemetry | Multiplexed on the worker's control connection | Implement in v1 | Ordering per worker is what matters; pub/sub fan-out is not needed with one frontend. |
| Router modes | RouterMode: RoundRobin, Random, KV, Direct, LeastLoaded, DeviceAwareWeighted (push_router.rs) | round_robin, least_loaded, kv_aware | Implement in v1 | Three policies show the progression load-blind -> load-aware -> cache-aware. |
| KV-aware cost function | logit = prefill_load_scale * adjusted_prefill_blocks + decode_blocks + active_request_cost_blocks, with overlap credit, host/disk tiers, softmax temperature (lib/router/scheduler/src/selector/reference.rs, worker-selection/src/reference_picker.rs) | Same structure without tiers and decay terms | Implement in v1 | Faithful core, fewer knobs. |
| KV indexer | RadixTree / ConcurrentRadixTreeCompressed / PositionalIndexer fed by KV events (lib/router/kv-indexer) | Single-owner prefix trie actor | Implement in v1 | Concurrency variants are optimizations; behavior is the same. |
| Block hashing | xxh3-based LocalBlockHash per block plus chained sequence hashes, LoRA/multimodal salts (lib/kv-hashing) | Chained xxh3 over token blocks | Implement in v1 | Shared hash contract between router and engine is the key idea. |
| Booking / optimistic load accounting | BookingHandle, RequestLeaseManager, RequestGuard track predicted load until release (lib/llm/src/kv_router/README.md) | booked_since_heartbeat counters released by a Drop guard | Implement in v1 | Without it, bursts all go to the same worker between heartbeats. |
| Router admission queue / busy rejection | dynamo-admission queue; busy-state aggregation; HTTP 529 when all workers busy (request-rejection-architecture.md) | Frontend in-flight cap (429) + worker bounded queues | Implement in v1 | Backpressure is a core distributed-systems concept. |
| Request cancellation | AsyncEngineContext stop_generating/kill, linked child contexts, worker observes is_stopped() (lib/runtime/src/pipeline/context.rs; request-cancellation-architecture.md) | tokio_util CancellationToken per request and per attempt, Cancel frame + socket close | Implement in v1 | Same propagation model. |
| Request migration | Migration operator replays generated tokens on a new worker up to migration_limit (lib/llm/src/migration.rs; request-migration-architecture.md) | Retry before first token; optional migration with token replay | Implement in v1 | Shows request ownership across failures. |
| Local worker inhibition | Failed worker inhibited DYN_RUNTIME_INHIBITED_DURATION_SECS (default 5 s) while discovery catches up (push_router.rs is_inhibited) | inhibit_ms = 5000 | Implement in v1 | Cheap and important. |
| Health checks | Canary health checks when idle (lib/runtime/src/health_check.rs), system status server | Engine health probe at start and when idle; /health /ready | Implement in v1 | Readiness gating. |
| Graceful shutdown | Unregister endpoints first, grace period (DYN_GRACEFUL_SHUTDOWN_GRACE_PERIOD_SECS), drain, cleanup (graceful-shutdown-architecture.md) | Draining -> drain -> Deregister | Implement in v1 | Same ordering. |
| Prefill/decode disaggregation | PrefillRouter operator sends max_tokens=1 prefill copy, receives disaggregated_params, routes decode (lib/llm/src/kv_router/prefill_router; disaggregated-serving.md) | PrefillRouter + KvHandle + pull-based transfer between mock workers | Implement in v1 (late milestone) | Resume differentiator; implemented after reliability is solid (M11). |
| Conditional disaggregation | Previews decode, decides local vs remote prefill from prompt, cache and load | Static prompt-length threshold | Later version | Needs disagg baseline first. |
| KV transfer (NIXL) | NIXL GPU-to-GPU over NVLink/IB/PCIe; backend-specific metadata (vLLM block ids, SGLang bootstrap, TRT-LLM opaque state) | TCP transfer of simulated KV bytes between mock workers; real GPU transfer studied only | Study, do not implement | Real transfer belongs to the engine connector; reproducing NIXL is out of scope. |
| KV block manager / offloading (KVBM, LMCache) | Multi-tier KV (GPU/host/disk), host/disk cache hit weights in routing | Single-tier mock block manager | Later version | EXT-05. |
| Mocker engine | Live mocker workers that register with the runtime (lib/mocker, components/src/dynamo/mocker) | MockEngine inside the worker | Implement in v1 | Same idea: test distributed behavior without GPUs. |
| Planner / autoscaling | Planner adjusts worker counts from frontend/worker signals (components/src/dynamo/planner) | None | Later version | EXT-07. |
| Kubernetes operator, Helm, Grove | deploy/ operator, Helm charts | docker-compose | Out of scope | Operations, not inference systems. |
| Multimodal, LoRA, session affinity, global router, encode workers | Many crates (lib/lora, session-affinity, global-router, EncoderRouter) | None | Out of scope | Breadth without new core concepts for v1. |
| Observability | Prometheus metrics catalog, OTLP traces, structured logs (observability-architecture.md) | Prometheus + JSON logs with request_id; OTLP later | Implement in v1 | Needed to explain results. |
<!-- /GENERATED:dynamo_comparison -->

## 6. Design implications for Mini Dynamo

1. **Three planes, one owner each.** Dynamo separates discovery, request and event planes. Mini Dynamo keeps the separation as message types and connections, but runs discovery and events over one worker-initiated connection (ADR-003, ADR-004).
2. **Tokenize at the edge.** Routing on tokens is what makes KV-aware routing possible (ADR-005).
3. **Selection is not dispatch.** Dynamo's KV router "selects and books, never dispatches". Mini Dynamo's Router returns a `RoutingDecision` with a booking; RequestManager dispatches.
4. **Engine owns KV; orchestrator owns hints.** Never treat the index as truth.
5. **Failure classification is a design artifact.** Which errors inhibit a worker, which are retried, and which reach the client must be written down before coding (RULE-007, RULE-011, DM-19).
6. **A mock engine is a first-class backend.** Dynamo ships one; so does Mini Dynamo.

## Reproducing this analysis

```bash
git clone https://github.com/ai-dynamo/dynamo.git && cd dynamo
git checkout d48216c0e2349a25b9185c107e826513490b8f8c
# then, from the mini-dynamo repo:
DYNAMO_SRC=/path/to/dynamo python3 -m pytest tests/architecture -k dynamo_paths
```

The test checks that every path cited in `research_evidence` and in each component's `dynamo_equivalent` still exists. If upstream moves a file, the test names it, and this report is updated with the new location and a note on what changed.
