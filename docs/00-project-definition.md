# 00 - Project Definition

## Vision

Mini Dynamo is an educational and experimental distributed LLM inference system inspired by NVIDIA Dynamo. It reproduces Dynamo's core mechanisms (a tokenizing frontend, worker discovery, load-aware and KV-cache-aware routing, request lifecycle with cancellation, timeouts and migration, backpressure, and prefill/decode disaggregation) in a codebase small enough to read in a weekend and real enough to benchmark on GPUs.

It emphasizes real systems behavior over the appearance of Dynamo's architecture: real processes, real sockets, real failures, real measurements.

## Objectives

| ID | Objective |
|---|---|
| BR-001 | Understand and explain every hop of a request in distributed inference. |
| BR-002 | A portfolio-grade system that runs in minutes and produces real numbers. |
| BR-003 | Reproducible measurement of TTFT, ITL, throughput and queueing delay. |
| BR-004 | Implement and measure KV-aware routing and prefill/decode disaggregation. |
| BR-005 | Explicit, tested reliability: cancellation, deadlines, backpressure, worker failure. |
| BR-006 | Run all distributed behavior on a CPU laptop; real inference on GPUs. |
| BR-007 | A traceable architecture where every change shows its impact. |

Details and success metrics: [02-srs.md](02-srs.md#1-business-requirements).

## Scope (v1 = milestones M0-M11)

<!-- GENERATED:scope -->
| Area | FR | Capability | Priority | Milestone |
|---|---|---|---|---|
| Request Gateway | FR-001 | Accept completion requests | Must | M5 |
| Request Gateway | FR-002 | Validate requests | Must | M5 |
| Request Gateway | FR-003 | Assign request identifiers | Must | M5 |
| Request Gateway | FR-004 | Stream responses (SSE) | Must | M5 |
| Request Gateway | FR-005 | Non-streaming responses | Must | M5 |
| Request Gateway | FR-006 | Tokenize prompts | Must | M5 |
| Request Gateway | FR-007 | Health, readiness and models endpoints | Must | M6 |
| Request Lifecycle | FR-008 | Track request state | Must | M1 |
| Request Lifecycle | FR-009 | Enforce request deadline | Must | M8 |
| Request Lifecycle | FR-010 | Cancel on client disconnect | Must | M8 |
| Request Lifecycle | FR-011 | Complete requests | Must | M2 |
| Request Lifecycle | FR-012 | Recover from worker failure | Must | M8 |
| Router | FR-013 | Maintain eligible worker set | Must | M6 |
| Router | FR-014 | Round-robin policy | Must | M6 |
| Router | FR-015 | Least-loaded policy | Must | M6 |
| Router | FR-016 | KV-aware policy | Must | M10 |
| Router | FR-017 | Handle unavailable or overloaded workers | Must | M7 |
| Router | FR-018 | Local inhibition of failed workers | Should | M8 |
| Worker Management | FR-019 | Worker registration | Must | M6 |
| Worker Management | FR-020 | Heartbeats and lease expiry | Must | M6 |
| Worker Management | FR-021 | Readiness gating | Must | M6 |
| Worker Management | FR-022 | Graceful drain and shutdown | Must | M8 |
| Worker Management | FR-023 | Detect worker failure | Must | M8 |
| Inference Execution | FR-024 | Engine adapter abstraction | Must | M2 |
| Inference Execution | FR-025 | Mock engine | Must | M2 |
| Inference Execution | FR-026 | Real GPU engine via vLLM | Must | M9 |
| Inference Execution | FR-027 | Stream tokens in order | Must | M2 |
| Inference Execution | FR-028 | Handle inference errors | Must | M8 |
| Inference Execution | FR-029 | Abort engine work on cancellation | Must | M8 |
| KV-Cache Management | FR-030 | Compute chained block hashes | Must | M10 |
| KV-Cache Management | FR-031 | Publish KV events | Must | M10 |
| KV-Cache Management | FR-032 | Maintain prefix index | Must | M10 |
| KV-Cache Management | FR-033 | Invalidate KV state of removed workers | Must | M10 |
| KV-Cache Management | FR-034 | Mock paged KV block manager | Must | M10 |
| Scheduling | FR-035 | Bounded worker queue and backpressure | Must | M7 |
| Scheduling | FR-036 | Worker admission control | Must | M7 |
| Scheduling | FR-037 | FCFS dispatch and queued cancellation | Must | M7 |
| Scheduling | FR-038 | Report load | Must | M6 |
| Scheduling | FR-039 | Frontend global admission | Should | M7 |
| Disaggregation | FR-040 | Prefill and decode worker roles | Should | M11 |
| Disaggregation | FR-041 | Prefill hop | Should | M11 |
| Disaggregation | FR-042 | KV transfer between workers | Should | M11 |
| Disaggregation | FR-043 | Transfer failure fallback | Should | M11 |
| Observability | FR-044 | Prometheus metrics | Must | M3 |
| Observability | FR-045 | Structured logs | Must | M3 |
| Observability | FR-046 | Per-request timing record | Must | M3 |
| Observability | FR-047 | System status endpoint | Should | M6 |
| Benchmarking | FR-048 | Workload generation | Must | M3 |
| Benchmarking | FR-049 | Concurrency and rate modes | Must | M3 |
| Benchmarking | FR-050 | Client-side latency and throughput | Must | M3 |
| Benchmarking | FR-051 | GPU utilization sampling | Should | M9 |
| Benchmarking | FR-052 | Export results | Must | M3 |
<!-- /GENERATED:scope -->

### Architectural scope decision

The blueprint asked whether v1 should be single-process, multi-process, multi-GPU or multi-node. Decision ([ADR-001](08-architecture-decisions/ADR-001-architecture-style.md)):

| Option | Verdict | Why |
|---|---|---|
| Single process | Rejected as the target, used as the M2 stepping stone | No serialization, no partial failure, no network: it hides what the project exists to teach. |
| **Multi-process, single host** | **v1** | Smallest architecture with real distributed behavior: a worker can crash while the frontend lives, a socket can be cut mid-stream, cancellation must cross a process boundary. |
| Multi-GPU (one worker per GPU) | v1 when hardware allows (M9) | Data parallelism needs no new interfaces: N workers register, each pinned with `CUDA_VISIBLE_DEVICES`. |
| Multi-node | Later (EXT-04) | All planes are already TCP; moving a worker to another host changes an address, not an interface. Needs relative deadlines or NTP and auth on internal ports. |

Capabilities that can be added later **without redesigning core interfaces**: multi-node, more routing policies, msgpack codec (versioned frames), etcd discovery (behind the registry trait), more engines (behind the Engine trait), KV tiers (new optional field in KvEvent), autoscaling (consumes existing metrics).

### Capability dependency analysis

The blueprint listed 18 candidate capabilities. All 18 are in v1, but ordered by dependency (see [10-implementation-roadmap.md](10-implementation-roadmap.md)):

```text
request model ─► worker + mock engine ─► streaming ─► metrics/bench
      └────────► request plane (process boundary) ─► gateway ─► registry/discovery
                         └─► load balancing ─► queues/admission/backpressure
                                   └─► cancellation + timeouts ─► failure handling
                                             └─► GPU engine ─► KV awareness ─► P/D + KV transfer
```

KV-aware routing needs block hashes (tokenizing frontend) and KV events (worker lifecycle and control plane). Disaggregation needs roles in registration, a router that can target a pool, and a working failure story (because a transfer adds a new failure point). That is why they come last.

## Non-goals

- Reimplementing model execution, attention kernels or continuous batching for real GPUs (vLLM does this).
- Kubernetes operator, Helm, multi-tenant auth, chat templates, tools, multimodal, LoRA.
- Production-grade high availability (the frontend is a single point of failure).
- Matching Dynamo's performance.

## Inference backend responsibilities

| Concern | Owner |
|---|---|
| HTTP API, validation, tokenization, request ids | Mini Dynamo (frontend) |
| Request lifecycle, deadlines, cancellation, retry/migration | Mini Dynamo (frontend) |
| Worker membership, health, routing, KV prefix index | Mini Dynamo (frontend) |
| Admission control and bounded queue per worker | Mini Dynamo (worker) |
| Continuous batching, paged attention, KV memory, sampling | Inference engine (vLLM) / MockEngine simulation |
| CUDA kernels, GPU memory, NCCL, tensor parallelism | vLLM + CUDA |
| Model-specific: weights, tokenizer, max length | Model files + vLLM |
| KV transfer between GPUs | vLLM KV connector / NIXL (studied); simulated by Mini Dynamo between mock workers |

Duplication is intentional in one place only: MockEngine simulates the engine's batching and KV management so distributed behavior can be studied without a GPU. It is calibrated against vLLM (EXP-03).

## Assumptions, hardware and open questions

<!-- GENERATED:assumptions -->
| ID | Assumption | Provisional |
|---|---|---|
| A-01 | v1 runs on a single Linux host. Multi-node is a later extension; all network code still uses TCP so moving a worker to another host is a config change. | no |
| A-02 | GPU model, count and memory are unknown at blueprint time. Provisional topology: 1-4 NVIDIA GPUs, >= 16 GB each, PCIe, no NVLink assumed. Replace after OQ-01. | yes |
| A-03 | Reference model for GPU work: a small instruct model that fits one GPU with room for KV cache (e.g. Qwen2.5-0.5B/1.5B-Instruct). Final choice after OQ-01. | yes |
| A-04 | vLLM is the only real engine in v1. SGLang is a later adapter behind the same Engine trait. | no |
| A-05 | One frontend. The registry lives in its memory; there is no etcd/NATS. | no |
| A-06 | Clocks: one host, so absolute deadlines in unix ms are safe. Multi-host needs NTP or relative deadlines. | no |

| ID | Open question | Impact | Blocks |
|---|---|---|---|
| OQ-01 | Output of `nvidia-smi`, `nvidia-smi topo -m`, `nproc`, `free -g`, `nvcc --version` on the GPU machine. | Fixes the GPU topology diagram, model choice, worker count for EXP-01..EXP-07. Does not change architecture. | M9 |
| OQ-02 | Which model to standardize on (depends on OQ-01). | Benchmark numbers only. | M9 |
| OQ-03 | Which vLLM version to pin. | IF-014 and IF-022 details (KV event format). | M9 |
| OQ-04 | How to align vLLM's block hashes with Mini Dynamo's: translate in the sidecar from token ids (proposed) or adopt vLLM's hash. | IF-022 contract; FR-030 for vllm mode. | M10 |
| OQ-05 | Is a single frontend acceptable for v1 (no HA)? | Proposed yes; HA is EXT-08. | none |
<!-- /GENERATED:assumptions -->

**Hardware.** I could not inspect your GPU machine from this environment. To replace the provisional GPU topology (A-02), run on the GPU machine and share the output:

```bash
nvidia-smi
nvidia-smi topo -m          # PCIe/NVLink topology
nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv
nvcc --version || true      # CUDA toolkit
nproc && free -g            # CPU cores, RAM
```

None of these answers changes the architecture; they set the model, worker count and experiment sizes.

## Dependencies

| Dependency | Used by | Why |
|---|---|---|
| tokio, tokio-util | all Rust crates | async runtime, CancellationToken, codecs |
| axum | Gateway, /metrics | HTTP + SSE |
| serde, serde_json | md-protocol | wire types |
| tokenizers | Preprocessor | HF tokenizer parity (vllm mode) |
| xxhash-rust | md-protocol | block hashes (same family Dynamo uses) |
| prometheus | md-metrics | metrics |
| tracing, tracing-subscriber | all | structured logs |
| reqwest | RemoteVllmEngine, md-bench | HTTP client |
| vLLM (pinned, OQ-03), FastAPI, uvicorn | md-engine-vllm | real engine |
