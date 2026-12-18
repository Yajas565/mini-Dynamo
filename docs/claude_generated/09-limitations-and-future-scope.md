<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# 09 - Limitations, Failure Analysis and Future Scope

Mini Dynamo is an educational system. Its simplifications are listed here so that no result is mistaken for production behavior.

## Limitations

### Intentional limitations

| ID | What is limited | Why | Impact | Addressable later | Required change |
|---|---|---|---|---|---|
| LIM-I01 | Only /v1/completions (no chat, tools, embeddings, multimodal). | No new systems concepts. | Clients must send raw prompts. | Yes | Add chat template step in Preprocessor; Gateway route. |
| LIM-I02 | No etcd/NATS/ZMQ/Kubernetes. | ADR-003/004. | Single frontend; no pub/sub fan-out. | Yes | Implement Discovery trait over etcd; split event plane (EXT-08). |
| LIM-I03 | Single frontend, no HA. | Scope. | Frontend crash fails in-flight requests. | Yes | External discovery + multiple frontends + router state sync (EXT-08). |
| LIM-I04 | No LoRA, session affinity, priority classes, multi-model. | Breadth over depth. | One model per deployment. | Yes | Add fields to RouteQuery and WorkerRegistration. |

### Technical limitations

| ID | What is limited | Why | Impact | Addressable later | Required change |
|---|---|---|---|---|---|
| LIM-T01 | JSON frames, one TCP connection per request. | Debuggability. | Extra per-request overhead (measured). | Yes | msgpack + multiplexed pooled connections (EXT-10), version bump of IF-010. |
| LIM-T02 | Prefix index is single-threaded actor. | Simplicity. | May bottleneck at very high event rates. | Yes | Sharded or concurrent trie behind same IF-008. |
| LIM-T03 | KV transfer moves simulated bytes between mock workers; no real GPU KV transfer with vLLM. | Real transfer needs vLLM's KV connector (NIXL) and matching memory layouts. | Disagg results are for the mock engine only. | Partially | Integrate vLLM NixlConnector via kv_transfer_params; KvHandle carries engine metadata instead of blocks. |
| LIM-T04 | vLLM mode KV events depend on vLLM's event publisher and hash translation (OQ-04). | Engine owns KV. | KV-aware routing in vllm mode may lag mock mode. | Yes | Sidecar translation layer. |
| LIM-T05 | No per-token inactivity timeout; a frozen worker holds its requests until their deadline. | Keep timeouts to one concept in v1. | Longer stalls under FM-03. | Yes | Add response inactivity timeout to IF-009 (Dynamo has DYN_HTTP_BACKEND_STREAM_TIMEOUT_SECS). |

### Hardware limitations

| ID | What is limited | Why | Impact | Addressable later | Required change |
|---|---|---|---|---|---|
| LIM-H01 | Data parallelism only (one worker per GPU); no tensor/pipeline parallelism orchestration. | TP is the engine's concern; GPU count unknown (OQ-01). | Models must fit one GPU. | Yes | Worker registers with tp_size and owns several GPUs; sidecar passes tensor_parallel_size. |
| LIM-H02 | No NVLink/RDMA assumptions. | Unknown topology. | Transfer experiments use TCP. | Yes | Topology-aware transfer (EXT-04). |

### Educational limitations

| ID | What is limited | Why | Impact | Addressable later | Required change |
|---|---|---|---|---|---|
| LIM-E01 | Simplified KV cost function (no tier weights, overlap decay, softmax by default). | Understandability. | Routing quality may be lower than Dynamo's. | Yes | Add terms to FR-016; config fields. |
| LIM-E02 | Mock engine latency model is linear. | Teaching model. | Mock results are qualitative until calibrated (EXP-03). | Yes | Piecewise model from measurements. |

### Performance limitations

| ID | What is limited | Why | Impact | Addressable later | Required change |
|---|---|---|---|---|---|
| LIM-P01 | No zero-copy, no CUDA graphs control, JSON hot path. | Not the goal. | Mini Dynamo will add more overhead than Dynamo. | Partially | msgpack, connection reuse, arc-swap snapshots. |
| LIM-P02 | Single host; loopback networking. | A-01. | Network effects understated. | Yes | Run workers on a second host; add tc netem experiments. |

## Failure analysis

What v1 recovers from (`yes`), partially handles (`partial`), or turns into a request failure. Mini Dynamo does **not** claim production-grade fault tolerance: the frontend is a single point of failure.

| ID | Component | Failure | Detection | Impact | Recovery | v1 | Interfaces | Requirements |
|---|---|---|---|---|---|---|---|---|
| FM-01 | C-01/CT-01 | Frontend process crash | Workers: control connection reset. Clients: connection reset. | All in-flight requests fail; no new requests. | Restart frontend (systemd/compose). Workers reconnect and re-register (NFR-011). Requests are NOT recovered in v1. | partial | IF-016, IF-001 | NFR-011 |
| FM-02 | CT-02 | Worker crash (kill -9) | Request-plane socket reset (<100 ms); control connection reset. | Its in-flight requests interrupted. | Retry before first token; migrate after first token if migration_limit > 0; else Failed(worker_failed). | yes | IF-010, IF-016, IF-032 | FR-012, FR-023 |
| FM-03 | CT-02 | Worker frozen (SIGSTOP, GC pause, deadlock) | Lease expiry (lease_ttl_ms); request deadlines. | Requests on it stall until deadline. | Unavailable after TTL; stalled requests time out (v1 has no per-token inactivity timeout - see LIM-T05). | partial | IF-016 | FR-020, FR-009 |
| FM-04 | C-17 | Inference backend (vLLM) crash | Sidecar HTTP stream drops; health probe fails. | Engine-level errors for in-flight requests. | Error frames engine_dead (retryable); worker Failed -> Deregister; supervisor restarts. | yes | IF-013, IF-035 | FR-028 |
| FM-05 | X-GPU | GPU out of memory | vLLM raises / mock: no free blocks. | One request fails, or preemption increases latency. | Error{oom, retryable:false}. Worker stays Ready. Admission (FR-036) checks free blocks to make this rare. | yes | IF-012 | FR-028, FR-036 |
| FM-06 | C-16 | KV transfer failure | Pull error/timeout. | Higher TTFT. | Decode does local prefill (FR-043). Prefill frees blocks via TTL. | yes | IF-026, IF-027 | FR-043 |
| FM-07 | C-04 | Request timeout | Deadline timer. | Request ends TimedOut. | Cancel downstream (RULE-006). | yes | IF-005, IF-010 | FR-009 |
| FM-08 | C-01 | Client disconnection | Body drop in axum. | Wasted compute if not propagated. | Cancellation propagates (WF-03). | yes | IF-001, IF-010 | FR-010 |
| FM-09 | C-12 | Queue overflow | queue_depth == max_queue. | Rejections. | overloaded -> retry once elsewhere -> 429. | yes | IF-011, IF-010 | FR-035, FR-017 |
| FM-10 | C-15/C-09 | Worker registration failure | RegisterReject or no ack in 2 s. | Worker not used. | Reject: exit 1 with reason. No ack: retry with backoff. | yes | IF-016 | FR-019 |
| FM-11 | C-04 | Partial request completion (failure after some tokens, no migration) | StreamIncomplete after tokens delivered. | Client has partial text. | SSE error event with worker_failed; usage reports delivered tokens. With migration_limit > 0: migration. | yes | IF-001, IF-010 | FR-012, RULE-015 |
| FM-12 | C-07 | KV event loss or reordering | event_id gap. | Stale routing hints (performance only). | Mark stale; ignore worker's overlap until Cleared+resync. | yes | IF-019, IF-020 | FR-032, RULE-009 |
| FM-13 | network | Network partition between frontend and a worker | Connect/heartbeat timeouts. | Same as FM-03 from the frontend's view. The worker keeps running orphaned streams until it notices socket errors. | Worker cancels requests whose request-plane socket errors; deadlines bound the rest. (v1 runs on one host so this is mainly a simulated test.) | partial | IF-010, IF-016 | FR-023 |

## Future extensions

| ID | Extension | New components | Affected | New interfaces | Modified interfaces | Data changes | Dependencies | Risks | Phase |
|---|---|---|---|---|---|---|---|---|---|
| EXT-01 | Conditional disaggregation | - | C-08 | - | IF-023 | PrefillOutcome gains Bypass(reason) | M11 | Policy tuning | after M11 |
| EXT-02 | Router softmax sampling + overlap decay + tier weights | - | C-05 | - | IF-006 | Router config | M10 | Nondeterminism (seeded RNG) | after M10 |
| EXT-03 | Real KV transfer with vLLM NixlConnector | - | C-16, C-17, C-08 | - | IF-013, IF-025, IF-026 | KvHandle carries kv_transfer_params | M11, GPU pair | vLLM version churn; RDMA setup | v2 |
| EXT-04 | Multi-node | - | C-09, C-10, C-11 | - | IF-010, IF-016 | relative deadlines | NTP or relative deadlines, auth on internal planes | Security of internal planes | v2 |
| EXT-05 | KV offload tier (GPU -> host -> disk) in mock | MockTieredBlockManager | C-14, C-07, C-05 | - | IF-018, IF-008 | KvEvent gains tier | M10 | Complexity | M12 stretch |
| EXT-06 | Speculative decoding / prefix caching knobs | - | C-17 | - | IF-013 | sampling options | M9 | Engine-specific | v2 |
| EXT-07 | Planner / autoscaling | Planner | C-06 | Planner -> process supervisor | - | scaling targets | M8 metrics | Oscillation | v2 |
| EXT-08 | HA frontends with etcd discovery | EtcdDiscovery | C-06, C-09, C-15 | Discovery trait | IF-016, IF-019 | router booking sync | ADR-004 trait | Inconsistent load views | v2 |
| EXT-09 | LoRA-aware routing | - | C-05, C-17 | - | IF-006, IF-016 | loaded adapters in LoadReport | M10 | - | v2 |
| EXT-10 | msgpack + pooled multiplexed request plane | - | C-10, C-11, C-20 | - | IF-010 (v2) | stream ids in frames | M4 | Head-of-line blocking | after M9 |
| EXT-11 | OpenTelemetry tracing | - | C-18, C-01, C-11 | OTLP export | IF-010 (trace context field) | trace_id | M3 | - | any |
| EXT-12 | Kubernetes deployment | - | - | - | - | - | EXT-08 | Ops effort | out of scope |

## NVIDIA Dynamo capabilities and their classification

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
