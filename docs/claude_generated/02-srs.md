<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# 02 - Software Requirements Specification

IEEE 29148-style SRS for Mini Dynamo v1 (milestones M0-M11). Requirements describe Mini Dynamo, not NVIDIA Dynamo. Every requirement has a stable ID; IDs are never reused.

Conventions: **Must** = v1 cannot ship without it; **Should** = planned for v1, may slip; NFR class **hard** = pass/fail, **proposed_target** = a number to confirm after first measurement, **experimental** = an objective to measure and report, without a target.

Business requirements (BR) are project and learning goals. Functional requirements (FR) are runtime behavior of the system.

## 1. Business requirements

| ID | Name | Kind | Objective | Why | Outcome | Stakeholder | Success metric | Related FRs |
|---|---|---|---|---|---|---|---|---|
| BR-001 | Understand the request lifecycle of distributed inference | educational | Build, by hand, every hop a request takes from HTTP to GPU and back. | Inference engineering interviews probe exactly this: who owns a request, where it queues, what happens on failure. | Owner can explain each hop and its failure behavior without notes. | Project owner (learner) | Every workflow in docs/03-architecture.md can be traced in logs of a real run by request_id. | FR-001, FR-005, FR-008, FR-011, FR-024, FR-027, FR-045 |
| BR-002 | Portfolio-grade, demonstrable system | project | A system a hiring team can run in minutes and that produces real numbers. | Single flagship resume project for inference-engineering roles. | `docker compose up` + one bench command reproduces the headline results. | Hiring teams at AI startups | Fresh clone to first benchmark result in < 15 minutes on a GPU box (measured once per release). | FR-004, FR-007, FR-026, FR-044, FR-052 |
| BR-003 | Reproducible performance measurement | experimental | Measure TTFT, ITL, throughput, queueing delay with reproducible workloads. | Claims without measurement are not credible; the mock engine must be calibrated against reality. | Benchmark reports with run metadata (commit, config, hardware, seed). | Project owner, reviewers | Re-running a seeded mock benchmark gives identical token counts and < 5% p50 latency drift. | FR-046, FR-048, FR-049, FR-050, FR-051, FR-052, FR-025 |
| BR-004 | Demonstrate Dynamo's distinctive ideas | experimental | Implement KV-aware routing and prefill/decode disaggregation and measure when they help. | These are what make Dynamo different from a plain load balancer; they are the resume differentiators. | Report: KV-aware vs round-robin on prefix-heavy traffic; disaggregated vs aggregated. | Hiring teams | Both comparisons published with methodology and honest negative results if any. | FR-016, FR-030, FR-031, FR-032, FR-034, FR-040, FR-041, FR-042 |
| BR-005 | Demonstrate reliability behavior | project | Cancellation, timeouts, backpressure and worker failure handled explicitly and tested. | What separates a system from a demo. | A chaos demo: kill a worker under load and show what happens to each request. | Hiring teams | Chaos test passes: zero hung requests, all failures classified (TS-031..TS-035). | FR-009, FR-010, FR-012, FR-017, FR-020, FR-022, FR-023, FR-035 |
| BR-006 | Run anywhere: laptop and GPU | project | All distributed behavior runs on a CPU laptop; real inference runs on one or more GPUs. | Fast iteration without a GPU; credibility with one. | engine=mock and engine=vllm behind the same interfaces. | Project owner | Full test suite minus GPU tests passes on a CPU-only machine. | FR-024, FR-025, FR-026 |
| BR-007 | Traceable architecture | project | Every requirement maps to components, interfaces, data and tests; changes show their impact. | Minimize redesign during implementation. | This repository's docs and explorer, generated from one data model and checked by tests. | Project owner | tests/architecture passes on every commit. | FR-044, FR-047 |

## 2. Functional requirements

### 2.1 Summary

| ID | Name | Category | Priority | Milestone | BR |
|---|---|---|---|---|---|
| FR-001 | Accept completion requests | Request Gateway | Must | M5 | BR-001 |
| FR-002 | Validate requests | Request Gateway | Must | M5 | BR-005 |
| FR-003 | Assign request identifiers | Request Gateway | Must | M5 | BR-001 |
| FR-004 | Stream responses (SSE) | Request Gateway | Must | M5 | BR-002 |
| FR-005 | Non-streaming responses | Request Gateway | Must | M5 | BR-001 |
| FR-006 | Tokenize prompts | Request Gateway | Must | M5 | BR-001, BR-004 |
| FR-007 | Health, readiness and models endpoints | Request Gateway | Must | M6 | BR-002 |
| FR-008 | Track request state | Request Lifecycle | Must | M1 | BR-001 |
| FR-009 | Enforce request deadline | Request Lifecycle | Must | M8 | BR-005 |
| FR-010 | Cancel on client disconnect | Request Lifecycle | Must | M8 | BR-005 |
| FR-011 | Complete requests | Request Lifecycle | Must | M2 | BR-001 |
| FR-012 | Recover from worker failure | Request Lifecycle | Must | M8 | BR-005 |
| FR-013 | Maintain eligible worker set | Router | Must | M6 | BR-001 |
| FR-014 | Round-robin policy | Router | Must | M6 | BR-004 |
| FR-015 | Least-loaded policy | Router | Must | M6 | BR-004 |
| FR-016 | KV-aware policy | Router | Must | M10 | BR-004 |
| FR-017 | Handle unavailable or overloaded workers | Router | Must | M7 | BR-005 |
| FR-018 | Local inhibition of failed workers | Router | Should | M8 | BR-005 |
| FR-019 | Worker registration | Worker Management | Must | M6 | BR-001 |
| FR-020 | Heartbeats and lease expiry | Worker Management | Must | M6 | BR-005 |
| FR-021 | Readiness gating | Worker Management | Must | M6 | BR-005 |
| FR-022 | Graceful drain and shutdown | Worker Management | Must | M8 | BR-005 |
| FR-023 | Detect worker failure | Worker Management | Must | M8 | BR-005 |
| FR-024 | Engine adapter abstraction | Inference Execution | Must | M2 | BR-006 |
| FR-025 | Mock engine | Inference Execution | Must | M2 | BR-003, BR-006 |
| FR-026 | Real GPU engine via vLLM | Inference Execution | Must | M9 | BR-002, BR-006 |
| FR-027 | Stream tokens in order | Inference Execution | Must | M2 | BR-001 |
| FR-028 | Handle inference errors | Inference Execution | Must | M8 | BR-005 |
| FR-029 | Abort engine work on cancellation | Inference Execution | Must | M8 | BR-005 |
| FR-030 | Compute chained block hashes | KV-Cache Management | Must | M10 | BR-004 |
| FR-031 | Publish KV events | KV-Cache Management | Must | M10 | BR-004 |
| FR-032 | Maintain prefix index | KV-Cache Management | Must | M10 | BR-004 |
| FR-033 | Invalidate KV state of removed workers | KV-Cache Management | Must | M10 | BR-004 |
| FR-034 | Mock paged KV block manager | KV-Cache Management | Must | M10 | BR-004 |
| FR-035 | Bounded worker queue and backpressure | Scheduling | Must | M7 | BR-005 |
| FR-036 | Worker admission control | Scheduling | Must | M7 | BR-005 |
| FR-037 | FCFS dispatch and queued cancellation | Scheduling | Must | M7 | BR-005 |
| FR-038 | Report load | Scheduling | Must | M6 | BR-001 |
| FR-039 | Frontend global admission | Scheduling | Should | M7 | BR-005 |
| FR-040 | Prefill and decode worker roles | Disaggregation | Should | M11 | BR-004 |
| FR-041 | Prefill hop | Disaggregation | Should | M11 | BR-004 |
| FR-042 | KV transfer between workers | Disaggregation | Should | M11 | BR-004 |
| FR-043 | Transfer failure fallback | Disaggregation | Should | M11 | BR-005 |
| FR-044 | Prometheus metrics | Observability | Must | M3 | BR-002, BR-007 |
| FR-045 | Structured logs | Observability | Must | M3 | BR-001 |
| FR-046 | Per-request timing record | Observability | Must | M3 | BR-003 |
| FR-047 | System status endpoint | Observability | Should | M6 | BR-007 |
| FR-048 | Workload generation | Benchmarking | Must | M3 | BR-003 |
| FR-049 | Concurrency and rate modes | Benchmarking | Must | M3 | BR-003 |
| FR-050 | Client-side latency and throughput | Benchmarking | Must | M3 | BR-003 |
| FR-051 | GPU utilization sampling | Benchmarking | Should | M9 | BR-003 |
| FR-052 | Export results | Benchmarking | Must | M3 | BR-002, BR-003 |

### 2.2 Specifications

#### FR-001 Accept completion requests

The Gateway shall accept POST /v1/completions with an OpenAI-compatible JSON body.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Gateway / Must / M5 |
| Actor | Client |
| Preconditions | Frontend started |
| Trigger | HTTP request |
| Inputs | DM-01 |
| Outputs | DM-02 passed to RequestManager |
| Main workflow | Parse JSON -> Validate (FR-002) -> Assign id (FR-003) -> Preprocess (FR-006) -> Submit (IF-005) -> Respond (FR-004/FR-005) |
| Alternative workflows | Unknown route -> 404 |
| Failure scenarios | Body > 1 MiB -> 413, Malformed JSON -> 400 |
| Business rules | RULE-001 |
| Components | C-01 Gateway |
| Interfaces | IF-001 |
| APIs | POST /v1/completions |
| Data entities | DM-01 |
| Acceptance criteria | curl with a valid body returns 200 and a completion, Invalid JSON returns 400 with an error body |
| Depends on | - |
| Business requirements | BR-001 |
| Verified by | TS-001 |

#### FR-002 Validate requests

The system shall reject requests violating the limits in NFR-021 before allocating any queue slot.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Gateway / Must / M5 |
| Actor | Gateway |
| Preconditions | - |
| Trigger | FR-001 |
| Inputs | DM-01 |
| Outputs | ValidRequest or 400 |
| Main workflow | Run all checks -> Collect all violations |
| Alternative workflows | - |
| Failure scenarios | Any violation -> 400 listing violations |
| Business rules | - |
| Components | C-02 RequestValidator |
| Interfaces | IF-003 |
| APIs | - |
| Data entities | DM-01, DM-19 |
| Acceptance criteria | Each limit has a test that returns 400, No RequestRecord is created for a rejected request |
| Depends on | FR-001 |
| Business requirements | BR-005 |
| Verified by | TS-002 |

#### FR-003 Assign request identifiers

Every accepted request shall get a unique request_id (UUIDv7) returned in the x-request-id header and used in every log line and frame for that request.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Gateway / Must / M5 |
| Actor | Gateway |
| Preconditions | - |
| Trigger | FR-001 |
| Inputs | - |
| Outputs | request_id |
| Main workflow | Generate UUIDv7 -> Attach to tracing span |
| Alternative workflows | Client-supplied x-request-id is logged as client_request_id, not trusted as the key |
| Failure scenarios | - |
| Business rules | - |
| Components | C-01 Gateway |
| Interfaces | IF-001 |
| APIs | - |
| Data entities | DM-02 |
| Acceptance criteria | Two concurrent requests never share an id, The id appears in frontend and worker logs |
| Depends on | FR-001 |
| Business requirements | BR-001 |
| Verified by | TS-003 |

#### FR-004 Stream responses (SSE)

With stream=true the Gateway shall send one SSE event per token chunk as soon as it arrives and end with data: [DONE].

| Field | Value |
|---|---|
| Category / priority / milestone | Request Gateway / Must / M5 |
| Actor | Gateway |
| Preconditions | - |
| Trigger | stream=true |
| Inputs | ClientEvent stream |
| Outputs | text/event-stream |
| Main workflow | Send headers -> Per chunk: detokenize incrementally, write event, flush -> Final event with finish_reason and usage -> [DONE] |
| Alternative workflows | - |
| Failure scenarios | Failure after headers -> error event then [DONE] |
| Business rules | RULE-015 |
| Components | C-01 Gateway, C-03 Preprocessor |
| Interfaces | IF-001, IF-005 |
| APIs | POST /v1/completions stream=true |
| Data entities | DM-11 |
| Acceptance criteria | First SSE event arrives before generation completes (TTFT < E2E), Event count == completion_tokens (one token per event in mock mode) |
| Depends on | FR-027 |
| Business requirements | BR-002 |
| Verified by | TS-004 |

#### FR-005 Non-streaming responses

With stream=false the Gateway shall aggregate the stream and return one JSON completion.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Gateway / Must / M5 |
| Actor | Gateway |
| Preconditions | - |
| Trigger | stream=false |
| Inputs | ClientEvent stream |
| Outputs | application/json |
| Main workflow | Collect chunks -> Return JSON on Finished |
| Alternative workflows | - |
| Failure scenarios | Failed -> mapped HTTP status |
| Business rules | - |
| Components | C-01 Gateway |
| Interfaces | IF-001, IF-005 |
| APIs | - |
| Data entities | DM-11 |
| Acceptance criteria | Text equals concatenation of the streaming run with the same seed |
| Depends on | FR-027 |
| Business requirements | BR-001 |
| Verified by | TS-001 |

#### FR-006 Tokenize prompts

The frontend shall tokenize the prompt (byte tokenizer in mock mode, the model's tokenizer.json in vllm mode) so routing can use token-level information.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Gateway / Must / M5 |
| Actor | Preprocessor |
| Preconditions | Tokenizer loaded |
| Trigger | FR-001 |
| Inputs | prompt |
| Outputs | token_ids |
| Main workflow | Encode -> Check max_prompt_tokens |
| Alternative workflows | - |
| Failure scenarios | Too long -> 400 |
| Business rules | - |
| Components | C-03 Preprocessor |
| Interfaces | IF-004, IF-036 |
| APIs | - |
| Data entities | DM-02 |
| Acceptance criteria | Token ids equal those produced by HF tokenizers for the same model |
| Depends on | - |
| Business requirements | BR-001, BR-004 |
| Verified by | TS-005 |

#### FR-007 Health, readiness and models endpoints

The Gateway shall expose /health (liveness), /ready (>=1 Ready worker) and /v1/models.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Gateway / Must / M6 |
| Actor | Client/orchestrator |
| Preconditions | - |
| Trigger | HTTP GET |
| Inputs | - |
| Outputs | JSON |
| Main workflow | Read registry |
| Alternative workflows | - |
| Failure scenarios | /ready -> 503 with zero Ready workers |
| Business rules | RULE-004 |
| Components | C-01 Gateway, C-06 WorkerRegistry |
| Interfaces | IF-002 |
| APIs | GET /health, GET /ready, GET /v1/models |
| Data entities | DM-06 |
| Acceptance criteria | /ready flips to 200 within one heartbeat after the first worker is Ready |
| Depends on | FR-019 |
| Business requirements | BR-002 |
| Verified by | TS-006 |

#### FR-008 Track request state

The RequestManager shall create a RequestRecord on admission and move it only through the transitions in DM-04.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Lifecycle / Must / M1 |
| Actor | RequestManager |
| Preconditions | - |
| Trigger | IF-005 |
| Inputs | DM-02 |
| Outputs | DM-03 |
| Main workflow | Created -> Queued -> Dispatched -> Streaming -> Completed |
| Alternative workflows | Retrying between Dispatched/Streaming and Dispatched |
| Failure scenarios | Invalid transition -> bug: logged at error and request Failed(internal) |
| Business rules | RULE-010 |
| Components | C-04 RequestManager |
| Interfaces | IF-005 |
| APIs | - |
| Data entities | DM-03, DM-04 |
| Acceptance criteria | Property test: random event sequences never produce an invalid transition or two terminal states |
| Depends on | - |
| Business requirements | BR-001 |
| Verified by | TS-007 |

#### FR-009 Enforce request deadline

Each request shall carry an absolute deadline; when it passes the request ends as TimedOut and the worker stops work for it.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Lifecycle / Must / M8 |
| Actor | RequestManager, Worker |
| Preconditions | - |
| Trigger | Deadline reached |
| Inputs | deadline |
| Outputs | 504 or error event |
| Main workflow | select! on deadline sleep -> Cancel attempt token -> Worker sees cancel and aborts |
| Alternative workflows | Worker notices first: sends Error{deadline_exceeded} |
| Failure scenarios | - |
| Business rules | RULE-006 |
| Components | C-04 RequestManager, C-11 WorkerServer, C-12 AdmissionScheduler |
| Interfaces | IF-005, IF-010, IF-011 |
| APIs | - |
| Data entities | DM-02, DM-10 |
| Acceptance criteria | Request with timeout_ms=200 against a slow mock ends TimedOut within 200+50 ms, Worker active count returns to 0 |
| Depends on | FR-008, FR-010 |
| Business requirements | BR-005 |
| Verified by | TS-026 |

#### FR-010 Cancel on client disconnect

When the client disconnects, the request shall become Cancelled and its queue slot, engine slot and KV blocks shall be released.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Lifecycle / Must / M8 |
| Actor | Client |
| Preconditions | - |
| Trigger | HTTP connection closed |
| Inputs | - |
| Outputs | Cancel frame to worker |
| Main workflow | Body dropped -> CancellationToken cancelled -> RequestPlaneClient sends Cancel and closes -> Worker removes from queue or aborts engine request |
| Alternative workflows | Disconnect while queued at frontend -> never dispatched |
| Failure scenarios | Worker unreachable -> socket close is the signal |
| Business rules | RULE-005 |
| Components | C-01 Gateway, C-04 RequestManager, C-10 RequestPlaneClient, C-11 WorkerServer, C-12 AdmissionScheduler, C-13 EngineAdapter |
| Interfaces | IF-001, IF-005, IF-009, IF-010, IF-012 |
| APIs | - |
| Data entities | DM-03 |
| Acceptance criteria | After 100 cancelled streams, worker in-flight == 0 and KV free blocks == initial (NFR-012) |
| Depends on | FR-008 |
| Business requirements | BR-005 |
| Verified by | TS-027, TS-031 |

#### FR-011 Complete requests

A request shall complete exactly once with finish_reason (stop | length) and usage (prompt_tokens, completion_tokens).

| Field | Value |
|---|---|
| Category / priority / milestone | Request Lifecycle / Must / M2 |
| Actor | RequestManager |
| Preconditions | - |
| Trigger | Done frame |
| Inputs | Done |
| Outputs | Finished event |
| Main workflow | Record end time -> Release routing booking -> Emit timing record |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-010 |
| Components | C-04 RequestManager |
| Interfaces | IF-005 |
| APIs | - |
| Data entities | DM-03, DM-17 |
| Acceptance criteria | usage.completion_tokens equals tokens streamed |
| Depends on | FR-008 |
| Business requirements | BR-001 |
| Verified by | TS-001, TS-009 |

#### FR-012 Recover from worker failure

If a worker fails before the first token, the request shall be retried on another worker. If it fails after tokens were sent and migration_limit > 0, the request shall be re-issued with prompt + generated tokens on another worker, without re-sending tokens to the client.

| Field | Value |
|---|---|
| Category / priority / milestone | Request Lifecycle / Must / M8 |
| Actor | RequestManager |
| Preconditions | Another eligible worker exists |
| Trigger | TransportError or retryable Error frame |
| Inputs | attempt state |
| Outputs | New attempt |
| Main workflow | Classify error -> Exclude failed worker -> Route again -> Dispatch with continuation tokens |
| Alternative workflows | migration_limit == 0 and tokens sent -> Failed(worker_failed) |
| Failure scenarios | No other worker -> Failed |
| Business rules | RULE-007, RULE-011, RULE-015 |
| Components | C-04 RequestManager, C-05 Router, C-10 RequestPlaneClient |
| Interfaces | IF-006, IF-009, IF-032 |
| APIs | - |
| Data entities | DM-03, DM-10 |
| Acceptance criteria | Kill a worker under load: every request is Completed or Failed(worker_failed), none hangs, Migrated stream has no duplicated or missing token indexes |
| Depends on | FR-023 |
| Business requirements | BR-005 |
| Verified by | TS-032 |

#### FR-013 Maintain eligible worker set

The Router shall consider only workers that are Ready, match the requested role and model, and are not locally inhibited.

| Field | Value |
|---|---|
| Category / priority / milestone | Router / Must / M6 |
| Actor | Router |
| Preconditions | - |
| Trigger | IF-006 |
| Inputs | registry snapshot |
| Outputs | candidates |
| Main workflow | Filter |
| Alternative workflows | - |
| Failure scenarios | Empty -> NoWorkers |
| Business rules | RULE-002, RULE-014 |
| Components | C-05 Router, C-06 WorkerRegistry |
| Interfaces | IF-006, IF-007 |
| APIs | - |
| Data entities | DM-06 |
| Acceptance criteria | Draining and Unavailable workers never receive new requests |
| Depends on | FR-019 |
| Business requirements | BR-001 |
| Verified by | TS-015 |

#### FR-014 Round-robin policy

Router shall support round_robin over eligible workers.

| Field | Value |
|---|---|
| Category / priority / milestone | Router / Must / M6 |
| Actor | Router |
| Preconditions | - |
| Trigger | policy=round_robin |
| Inputs | - |
| Outputs | worker_id |
| Main workflow | Atomic counter mod n |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-05 Router |
| Interfaces | IF-006 |
| APIs | - |
| Data entities | DM-09 |
| Acceptance criteria | With 3 equal workers and 300 requests, each gets 100 +/- 1 |
| Depends on | FR-013 |
| Business requirements | BR-004 |
| Verified by | TS-016 |

#### FR-015 Least-loaded policy

Router shall support least_loaded: minimum of (reported active + queue_depth + optimistic bookings since last heartbeat).

| Field | Value |
|---|---|
| Category / priority / milestone | Router / Must / M6 |
| Actor | Router |
| Preconditions | - |
| Trigger | policy=least_loaded |
| Inputs | DM-08 |
| Outputs | worker_id |
| Main workflow | Compute load -> Pick min, random tie-break (seeded) |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-05 Router |
| Interfaces | IF-006, IF-007 |
| APIs | - |
| Data entities | DM-08, DM-09 |
| Acceptance criteria | A worker made artificially slow receives fewer requests than its peers |
| Depends on | FR-038 |
| Business requirements | BR-004 |
| Verified by | TS-017 |

#### FR-016 KV-aware policy

Router shall support kv_aware: cost(w) = prefill_load_scale * max(0, prompt_blocks - overlap_blocks(w)) + decode_blocks(w) + active_request_weight * active(w); pick minimum (optional softmax temperature). This is a simplified form of Dynamo's reference selector formula.

| Field | Value |
|---|---|
| Category / priority / milestone | Router / Must / M10 |
| Actor | Router |
| Preconditions | KV events flowing |
| Trigger | policy=kv_aware |
| Inputs | block_hashes, DM-15, DM-08 |
| Outputs | worker_id + overlap recorded in decision |
| Main workflow | find_matches -> Compute cost per worker -> Pick min |
| Alternative workflows | Indexer timeout -> overlap 0 (load-only) |
| Failure scenarios | - |
| Business rules | RULE-008, RULE-009 |
| Components | C-05 Router, C-07 KvIndexer |
| Interfaces | IF-006, IF-008 |
| APIs | - |
| Data entities | DM-09, DM-15 |
| Acceptance criteria | Unit test reproduces hand-computed costs, EXP-06: higher cache hit rate and lower TTFT than round_robin on shared-prefix workload |
| Depends on | FR-032, FR-030 |
| Business requirements | BR-004 |
| Verified by | TS-018 |

#### FR-017 Handle unavailable or overloaded workers

No eligible worker -> 503 NoWorkers. All eligible workers at queue limit -> 429 AllBusy.

| Field | Value |
|---|---|
| Category / priority / milestone | Router / Must / M7 |
| Actor | Router |
| Preconditions | - |
| Trigger | IF-006 |
| Inputs | - |
| Outputs | RouteError |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-003 |
| Components | C-05 Router, C-01 Gateway |
| Interfaces | IF-006, IF-001 |
| APIs | - |
| Data entities | DM-19 |
| Acceptance criteria | Zero workers -> 503 with Retry-After, Saturated workers -> 429 |
| Depends on | FR-013 |
| Business requirements | BR-005 |
| Verified by | TS-019 |

#### FR-018 Local inhibition of failed workers

After a transport failure to a worker, the Router shall skip it for inhibit_ms (default 5000) or until the registry changes its state, whichever comes first.

| Field | Value |
|---|---|
| Category / priority / milestone | Router / Should / M8 |
| Actor | Router |
| Preconditions | - |
| Trigger | RequestManager reports failure |
| Inputs | worker_id |
| Outputs | - |
| Main workflow | Insert into inhibit set with expiry |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-011 |
| Components | C-05 Router |
| Interfaces | IF-006 |
| APIs | - |
| Data entities | - |
| Acceptance criteria | Retry after failure never selects the same worker within inhibit_ms |
| Depends on | FR-012 |
| Business requirements | BR-005 |
| Verified by | TS-020 |

#### FR-019 Worker registration

A worker shall register with id, role, model, request address, protocol version and KV geometry; the frontend acks with lease parameters or rejects.

| Field | Value |
|---|---|
| Category / priority / milestone | Worker Management / Must / M6 |
| Actor | WorkerAgent |
| Preconditions | Engine healthy |
| Trigger | Worker start or reconnect |
| Inputs | DM-05 |
| Outputs | RegisterAck |
| Main workflow | Dial control port -> Send Register -> Receive Ack -> State Ready |
| Alternative workflows | Frontend down -> retry with backoff |
| Failure scenarios | Version or model mismatch -> RegisterReject, worker exits 1 |
| Business rules | RULE-004, RULE-016 |
| Components | C-15 WorkerAgent, C-09 ControlServer, C-06 WorkerRegistry |
| Interfaces | IF-016, IF-017 |
| APIs | - |
| Data entities | DM-05, DM-06 |
| Acceptance criteria | Worker appears in /status as Ready within 1 s of engine readiness |
| Depends on | - |
| Business requirements | BR-001 |
| Verified by | TS-012, TS-030 |

#### FR-020 Heartbeats and lease expiry

Workers send a heartbeat with load every heartbeat_ms; a worker without heartbeat for lease_ttl_ms becomes Unavailable, and after 2x lease_ttl_ms is removed.

| Field | Value |
|---|---|
| Category / priority / milestone | Worker Management / Must / M6 |
| Actor | WorkerAgent, WorkerRegistry |
| Preconditions | Registered |
| Trigger | Timer |
| Inputs | DM-08 |
| Outputs | Registry update |
| Main workflow | Send -> Registry refreshes lease |
| Alternative workflows | - |
| Failure scenarios | Missed -> Unavailable -> removed |
| Business rules | RULE-012 |
| Components | C-15 WorkerAgent, C-06 WorkerRegistry |
| Interfaces | IF-016, IF-017 |
| APIs | - |
| Data entities | DM-06, DM-08 |
| Acceptance criteria | SIGSTOP a worker: Unavailable within lease_ttl + 100 ms |
| Depends on | FR-019 |
| Business requirements | BR-005 |
| Verified by | TS-013, TS-035 |

#### FR-021 Readiness gating

A worker shall register only after its engine passes a health probe, and shall be routable only in state Ready.

| Field | Value |
|---|---|
| Category / priority / milestone | Worker Management / Must / M6 |
| Actor | WorkerAgent |
| Preconditions | - |
| Trigger | Startup |
| Inputs | - |
| Outputs | - |
| Main workflow | Start engine -> health_probe OK -> Register |
| Alternative workflows | - |
| Failure scenarios | Probe fails 3 times -> exit 1 |
| Business rules | RULE-004 |
| Components | C-15 WorkerAgent, C-13 EngineAdapter |
| Interfaces | IF-035, IF-016 |
| APIs | - |
| Data entities | DM-07 |
| Acceptance criteria | A worker whose model load takes 60 s receives no traffic during those 60 s |
| Depends on | - |
| Business requirements | BR-005 |
| Verified by | TS-014 |

#### FR-022 Graceful drain and shutdown

On SIGTERM a worker shall send Draining, stop admitting, finish in-flight work up to grace_ms (default 30 s), cancel the rest with retryable errors, deregister, and exit 0.

| Field | Value |
|---|---|
| Category / priority / milestone | Worker Management / Must / M8 |
| Actor | WorkerAgent |
| Preconditions | - |
| Trigger | SIGTERM/SIGINT |
| Inputs | - |
| Outputs | - |
| Main workflow | Draining -> drain() -> Deregister -> exit |
| Alternative workflows | Second signal -> immediate exit |
| Failure scenarios | - |
| Business rules | RULE-014 |
| Components | C-15 WorkerAgent, C-12 AdmissionScheduler, C-06 WorkerRegistry |
| Interfaces | IF-016, IF-034 |
| APIs | - |
| Data entities | DM-07 |
| Acceptance criteria | SIGTERM under load: zero client-visible failures for requests that fit in the grace period |
| Depends on | FR-019 |
| Business requirements | BR-005 |
| Verified by | TS-029 |

#### FR-023 Detect worker failure

The frontend shall treat as worker failure: control connection loss, lease expiry, or request-plane CannotConnect/Disconnected/StreamIncomplete.

| Field | Value |
|---|---|
| Category / priority / milestone | Worker Management / Must / M8 |
| Actor | Frontend |
| Preconditions | - |
| Trigger | Any of the signals |
| Inputs | - |
| Outputs | worker.removed / inhibition |
| Main workflow | Registry marks Unavailable -> Broadcast IF-032 -> KvIndexer drops state |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-011, RULE-012 |
| Components | C-06 WorkerRegistry, C-09 ControlServer, C-04 RequestManager, C-07 KvIndexer |
| Interfaces | IF-016, IF-017, IF-032, IF-021 |
| APIs | - |
| Data entities | DM-06 |
| Acceptance criteria | kill -9 worker: frontend logs worker.removed within 100 ms (connection loss path) |
| Depends on | FR-020 |
| Business requirements | BR-005 |
| Verified by | TS-032 |

#### FR-024 Engine adapter abstraction

Workers shall run inference only through the Engine trait so mock and real engines are interchangeable.

| Field | Value |
|---|---|
| Category / priority / milestone | Inference Execution / Must / M2 |
| Actor | Worker |
| Preconditions | - |
| Trigger | Dispatch |
| Inputs | EngineRequest |
| Outputs | EngineOutput stream |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-13 EngineAdapter, C-12 AdmissionScheduler |
| Interfaces | IF-012 |
| APIs | - |
| Data entities | DM-12 |
| Acceptance criteria | Same conformance test suite passes for MockEngine and RemoteVllmEngine |
| Depends on | - |
| Business requirements | BR-006 |
| Verified by | TS-008 |

#### FR-025 Mock engine

MockEngine shall simulate continuous batching with configurable step-time model, max batch size and KV block capacity, deterministic under a seed.

| Field | Value |
|---|---|
| Category / priority / milestone | Inference Execution / Must / M2 |
| Actor | Worker |
| Preconditions | - |
| Trigger | engine=mock |
| Inputs | EngineRequest |
| Outputs | tokens |
| Main workflow | Admit to running batch if blocks available -> Each step: prefill new + decode running -> Sleep step_time -> Emit tokens |
| Alternative workflows | - |
| Failure scenarios | Out of blocks -> preempt / oom |
| Business rules | - |
| Components | C-14 MockEngine, C-13 EngineAdapter |
| Interfaces | IF-012 |
| APIs | - |
| Data entities | DM-14 |
| Acceptance criteria | TTFT grows linearly with prompt length, ITL grows with batch size, Seeded runs are identical |
| Depends on | FR-024 |
| Business requirements | BR-003, BR-006 |
| Verified by | TS-025 |

#### FR-026 Real GPU engine via vLLM

With engine=vllm, the worker shall drive a vLLM sidecar on one GPU through the same Engine trait.

| Field | Value |
|---|---|
| Category / priority / milestone | Inference Execution / Must / M9 |
| Actor | Worker |
| Preconditions | GPU present, Model downloaded |
| Trigger | engine=vllm |
| Inputs | EngineRequest |
| Outputs | tokens |
| Main workflow | Spawn/attach sidecar -> Health probe -> Generate |
| Alternative workflows | - |
| Failure scenarios | Sidecar down -> engine_dead |
| Business rules | - |
| Components | C-13 EngineAdapter, C-17 VllmSidecar |
| Interfaces | IF-013, IF-014, IF-037 |
| APIs | - |
| Data entities | - |
| Acceptance criteria | Greedy output through Mini Dynamo equals greedy output from vLLM directly for 20 prompts |
| Depends on | FR-024 |
| Business requirements | BR-002, BR-006 |
| Verified by | TS-040, TS-041 |

#### FR-027 Stream tokens in order

Tokens shall flow engine -> worker -> frontend -> client without reordering or batching beyond one engine step.

| Field | Value |
|---|---|
| Category / priority / milestone | Inference Execution / Must / M2 |
| Actor | Worker, Frontend |
| Preconditions | - |
| Trigger | Engine step |
| Inputs | - |
| Outputs | Token frames |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-015 |
| Components | C-13 EngineAdapter, C-11 WorkerServer, C-10 RequestPlaneClient, C-04 RequestManager, C-01 Gateway |
| Interfaces | IF-012, IF-010, IF-009, IF-005 |
| APIs | - |
| Data entities | DM-11 |
| Acceptance criteria | Token.index strictly increasing; no gaps |
| Depends on | - |
| Business requirements | BR-001 |
| Verified by | TS-008, TS-009, TS-010, TS-011 |

#### FR-028 Handle inference errors

Engine errors shall be converted to Error frames with a code from DM-19 and a retryable flag; an engine that is dead makes the worker Failed.

| Field | Value |
|---|---|
| Category / priority / milestone | Inference Execution / Must / M8 |
| Actor | Worker |
| Preconditions | - |
| Trigger | Engine error |
| Inputs | - |
| Outputs | Error frame |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-007 |
| Components | C-13 EngineAdapter, C-11 WorkerServer, C-15 WorkerAgent |
| Interfaces | IF-010, IF-035 |
| APIs | - |
| Data entities | DM-19 |
| Acceptance criteria | Injected OOM yields error code oom and the worker stays Ready |
| Depends on | FR-024 |
| Business requirements | BR-005 |
| Verified by | TS-028 |

#### FR-029 Abort engine work on cancellation

A cancelled request shall be aborted in the engine within one engine step.

| Field | Value |
|---|---|
| Category / priority / milestone | Inference Execution / Must / M8 |
| Actor | Engine adapter |
| Preconditions | - |
| Trigger | CancellationToken |
| Inputs | - |
| Outputs | - |
| Main workflow | Mock: remove from batch, free blocks -> vLLM: drop stream + /abort |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-005 |
| Components | C-13 EngineAdapter, C-14 MockEngine, C-17 VllmSidecar |
| Interfaces | IF-012, IF-013 |
| APIs | - |
| Data entities | DM-14 |
| Acceptance criteria | After cancellation no further tokens are generated for that request (engine log) |
| Depends on | FR-010 |
| Business requirements | BR-005 |
| Verified by | TS-027, TS-042 |

#### FR-030 Compute chained block hashes

Prompt tokens shall be split into full blocks of kv_block_size; hash_i = xxh3_64(hash_{i-1} || tokens_i). Frontend and engine use the same function (md-protocol).

| Field | Value |
|---|---|
| Category / priority / milestone | KV-Cache Management / Must / M10 |
| Actor | Preprocessor, MockEngine |
| Preconditions | - |
| Trigger | Preprocess |
| Inputs | token_ids |
| Outputs | block_hashes |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-03 Preprocessor, C-14 MockEngine, C-20 WireProtocol |
| Interfaces | IF-004 |
| APIs | - |
| Data entities | DM-02, DM-13 |
| Acceptance criteria | Same prefix -> same leading hashes; one differing token changes that block's hash and all later ones |
| Depends on | FR-006 |
| Business requirements | BR-004 |
| Verified by | TS-036 |

#### FR-031 Publish KV events

Engines shall emit Stored when a full block is committed, Removed on eviction, Cleared on reset; the WorkerAgent shall forward them in order to the frontend.

| Field | Value |
|---|---|
| Category / priority / milestone | KV-Cache Management / Must / M10 |
| Actor | Engine, WorkerAgent |
| Preconditions | - |
| Trigger | Engine cache change |
| Inputs | - |
| Outputs | DM-13 |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | Gap -> Cleared + resync |
| Business rules | RULE-008 |
| Components | C-13 EngineAdapter, C-14 MockEngine, C-15 WorkerAgent, C-17 VllmSidecar, C-09 ControlServer |
| Interfaces | IF-018, IF-019, IF-022 |
| APIs | - |
| Data entities | DM-13 |
| Acceptance criteria | Replaying the event log reproduces the engine's resident block set |
| Depends on | FR-030 |
| Business requirements | BR-004 |
| Verified by | TS-037, TS-043, TS-052 |

#### FR-032 Maintain prefix index

The frontend shall keep a prefix index (worker -> blocks) from KV events and answer longest-prefix overlap per worker.

| Field | Value |
|---|---|
| Category / priority / milestone | KV-Cache Management / Must / M10 |
| Actor | KvIndexer |
| Preconditions | - |
| Trigger | IF-020 |
| Inputs | DM-13 |
| Outputs | DM-15 |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-009 |
| Components | C-07 KvIndexer, C-09 ControlServer |
| Interfaces | IF-008, IF-019, IF-020 |
| APIs | - |
| Data entities | DM-15 |
| Acceptance criteria | Index overlap equals the engine's true prefix hit for 1000 random requests (no evictions) |
| Depends on | FR-031 |
| Business requirements | BR-004 |
| Verified by | TS-038 |

#### FR-033 Invalidate KV state of removed workers

On worker removal or Cleared, all index entries for that worker shall be dropped.

| Field | Value |
|---|---|
| Category / priority / milestone | KV-Cache Management / Must / M10 |
| Actor | WorkerRegistry, KvIndexer |
| Preconditions | - |
| Trigger | worker.removed / Cleared |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-009 |
| Components | C-06 WorkerRegistry, C-07 KvIndexer |
| Interfaces | IF-021 |
| APIs | - |
| Data entities | DM-15 |
| Acceptance criteria | find_matches never returns a removed worker |
| Depends on | FR-032 |
| Business requirements | BR-004 |
| Verified by | TS-038 |

#### FR-034 Mock paged KV block manager

MockEngine shall hold KV in fixed-size blocks with ref counts, reuse matching prefix blocks (skipping their prefill cost), and evict unreferenced blocks LRU.

| Field | Value |
|---|---|
| Category / priority / milestone | KV-Cache Management / Must / M10 |
| Actor | MockEngine |
| Preconditions | - |
| Trigger | Admit/step/finish |
| Inputs | - |
| Outputs | KV events |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | No free block -> preempt |
| Business rules | RULE-008 |
| Components | C-14 MockEngine, C-13 EngineAdapter |
| Interfaces | IF-018 |
| APIs | - |
| Data entities | DM-14 |
| Acceptance criteria | Second request with same prompt has TTFT reduced by the cached fraction |
| Depends on | FR-025 |
| Business requirements | BR-004 |
| Verified by | TS-037, TS-039 |

#### FR-035 Bounded worker queue and backpressure

Each worker shall have a bounded waiting queue (max_queue); a full queue rejects with overloaded before any work.

| Field | Value |
|---|---|
| Category / priority / milestone | Scheduling / Must / M7 |
| Actor | AdmissionScheduler |
| Preconditions | - |
| Trigger | IF-011 |
| Inputs | DM-12 |
| Outputs | Accepted or Rejected |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-003 |
| Components | C-12 AdmissionScheduler, C-11 WorkerServer |
| Interfaces | IF-011, IF-010 |
| APIs | - |
| Data entities | DM-12 |
| Acceptance criteria | Queue depth never exceeds max_queue under 10x overload |
| Depends on | - |
| Business requirements | BR-005 |
| Verified by | TS-022 |

#### FR-036 Worker admission control

Dispatch from queue to engine only while in_flight < max_inflight and the engine reports enough free KV blocks for the prompt.

| Field | Value |
|---|---|
| Category / priority / milestone | Scheduling / Must / M7 |
| Actor | AdmissionScheduler |
| Preconditions | - |
| Trigger | Queue non-empty |
| Inputs | capacity |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-12 AdmissionScheduler, C-13 EngineAdapter |
| Interfaces | IF-011, IF-012 |
| APIs | - |
| Data entities | DM-12 |
| Acceptance criteria | in_flight never exceeds max_inflight |
| Depends on | FR-035 |
| Business requirements | BR-005 |
| Verified by | TS-023 |

#### FR-037 FCFS dispatch and queued cancellation

Dispatch shall be FCFS; cancelled or expired items are removed without reaching the engine.

| Field | Value |
|---|---|
| Category / priority / milestone | Scheduling / Must / M7 |
| Actor | AdmissionScheduler |
| Preconditions | - |
| Trigger | Slot free |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-005, RULE-006 |
| Components | C-12 AdmissionScheduler |
| Interfaces | IF-011 |
| APIs | - |
| Data entities | DM-12 |
| Acceptance criteria | Cancelled queued requests never appear in engine logs |
| Depends on | FR-035 |
| Business requirements | BR-005 |
| Verified by | TS-024 |

#### FR-038 Report load

Heartbeats shall carry queue_depth, in_flight, kv_blocks_used/total, and cumulative counters.

| Field | Value |
|---|---|
| Category / priority / milestone | Scheduling / Must / M6 |
| Actor | WorkerAgent |
| Preconditions | - |
| Trigger | Heartbeat timer |
| Inputs | - |
| Outputs | DM-08 |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-15 WorkerAgent, C-12 AdmissionScheduler |
| Interfaces | IF-016, IF-034 |
| APIs | - |
| Data entities | DM-08 |
| Acceptance criteria | /status matches worker /metrics within one heartbeat |
| Depends on | FR-019 |
| Business requirements | BR-001 |
| Verified by | TS-021 |

#### FR-039 Frontend global admission

The frontend shall reject with 429 when its in-flight count reaches max_inflight_frontend.

| Field | Value |
|---|---|
| Category / priority / milestone | Scheduling / Should / M7 |
| Actor | RequestManager |
| Preconditions | - |
| Trigger | IF-005 |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-001 |
| Components | C-04 RequestManager, C-01 Gateway |
| Interfaces | IF-005 |
| APIs | - |
| Data entities | DM-03 |
| Acceptance criteria | In-flight never exceeds the limit |
| Depends on | FR-008 |
| Business requirements | BR-005 |
| Verified by | TS-023 |

#### FR-040 Prefill and decode worker roles

Workers shall run as role aggregated, prefill or decode; routing keeps pools separate.

| Field | Value |
|---|---|
| Category / priority / milestone | Disaggregation / Should / M11 |
| Actor | Worker |
| Preconditions | - |
| Trigger | --role |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | Wrong role request -> Error{wrong_role} |
| Business rules | RULE-002 |
| Components | C-15 WorkerAgent, C-05 Router, C-11 WorkerServer |
| Interfaces | IF-016, IF-006 |
| APIs | - |
| Data entities | DM-05 |
| Acceptance criteria | Prefill workers never receive decode requests |
| Depends on | FR-019 |
| Business requirements | BR-004 |
| Verified by | TS-044 |

#### FR-041 Prefill hop

For prompts >= disagg_min_prompt_tokens, the frontend shall send a max_tokens=1 copy to a prefill worker, receive a KvHandle, then route the decode request with that handle.

| Field | Value |
|---|---|
| Category / priority / milestone | Disaggregation / Should / M11 |
| Actor | PrefillRouter |
| Preconditions | Prefill and decode pools non-empty |
| Trigger | IF-023 |
| Inputs | DM-02 |
| Outputs | DM-16 |
| Main workflow | Route prefill -> Dispatch -> Receive handle -> Route decode with handle |
| Alternative workflows | Short prompt -> aggregated/local prefill |
| Failure scenarios | See FR-043 |
| Business rules | RULE-013 |
| Components | C-08 PrefillRouter, C-05 Router, C-10 RequestPlaneClient |
| Interfaces | IF-023, IF-024, IF-025 |
| APIs | - |
| Data entities | DM-16 |
| Acceptance criteria | Decode worker logs show zero prefill compute for handed-off blocks |
| Depends on | FR-040 |
| Business requirements | BR-004 |
| Verified by | TS-044 |

#### FR-042 KV transfer between workers

The decode worker shall pull the handle's blocks from the prefill worker; the prefill worker frees them after Release or TTL.

| Field | Value |
|---|---|
| Category / priority / milestone | Disaggregation / Should / M11 |
| Actor | KvTransferService |
| Preconditions | - |
| Trigger | Decode admit with handle |
| Inputs | DM-16 |
| Outputs | Resident blocks |
| Main workflow | Pull -> Verify -> Release |
| Alternative workflows | - |
| Failure scenarios | See FR-043 |
| Business rules | RULE-013 |
| Components | C-16 KvTransferService, C-14 MockEngine |
| Interfaces | IF-026, IF-027 |
| APIs | - |
| Data entities | DM-16, DM-14 |
| Acceptance criteria | Transferred bytes == expected KV bytes; prefill free blocks restored after release |
| Depends on | FR-041 |
| Business requirements | BR-004 |
| Verified by | TS-044 |

#### FR-043 Transfer failure fallback

If prefill or pull fails, the decode worker shall prefill locally; the request still completes.

| Field | Value |
|---|---|
| Category / priority / milestone | Disaggregation / Should / M11 |
| Actor | Decode worker |
| Preconditions | - |
| Trigger | Pull error |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | RULE-013 |
| Components | C-08 PrefillRouter, C-16 KvTransferService, C-14 MockEngine |
| Interfaces | IF-023, IF-026, IF-027 |
| APIs | - |
| Data entities | DM-16 |
| Acceptance criteria | Kill prefill worker mid-transfer: request completes with higher TTFT |
| Depends on | FR-042 |
| Business requirements | BR-005 |
| Verified by | TS-044 |

#### FR-044 Prometheus metrics

Frontend and workers shall expose /metrics with the catalog in docs/03-architecture.md section 'Metric catalog'.

| Field | Value |
|---|---|
| Category / priority / milestone | Observability / Must / M3 |
| Actor | All processes |
| Preconditions | - |
| Trigger | Scrape |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-18 Metrics |
| Interfaces | IF-028, IF-029 |
| APIs | GET /metrics |
| Data entities | DM-17 |
| Acceptance criteria | Every catalog metric present |
| Depends on | - |
| Business requirements | BR-002, BR-007 |
| Verified by | TS-046 |

#### FR-045 Structured logs

Logs shall be JSON lines via tracing with request_id and worker_id fields on request-scoped events.

| Field | Value |
|---|---|
| Category / priority / milestone | Observability / Must / M3 |
| Actor | All processes |
| Preconditions | - |
| Trigger | - |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-01 Gateway, C-04 RequestManager, C-11 WorkerServer, C-15 WorkerAgent |
| Interfaces | - |
| APIs | - |
| Data entities | - |
| Acceptance criteria | `grep request_id` reconstructs a request's path across processes |
| Depends on | FR-008 |
| Business requirements | BR-001 |
| Verified by | TS-045 |

#### FR-046 Per-request timing record

Each terminal request shall emit a timing record: arrival, dispatch, accepted, first_token, last_token, tokens, attempts, worker, queue wait (worker-reported).

| Field | Value |
|---|---|
| Category / priority / milestone | Observability / Must / M3 |
| Actor | RequestManager |
| Preconditions | - |
| Trigger | Terminal state |
| Inputs | - |
| Outputs | DM-17 |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-04 RequestManager, C-18 Metrics |
| Interfaces | IF-028 |
| APIs | - |
| Data entities | DM-17 |
| Acceptance criteria | Server-side TTFT within 5 ms of bench-measured TTFT on localhost |
| Depends on | FR-008 |
| Business requirements | BR-003 |
| Verified by | TS-045 |

#### FR-047 System status endpoint

/status shall return workers with state, role, load and the frontend's in-flight count.

| Field | Value |
|---|---|
| Category / priority / milestone | Observability / Should / M6 |
| Actor | Gateway |
| Preconditions | - |
| Trigger | GET /status |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-01 Gateway, C-06 WorkerRegistry |
| Interfaces | IF-002 |
| APIs | GET /status |
| Data entities | DM-06 |
| Acceptance criteria | Reflects a worker kill within lease_ttl |
| Depends on | FR-019 |
| Business requirements | BR-007 |
| Verified by | TS-006 |

#### FR-048 Workload generation

Generate requests from a seeded spec: ISL/OSL (fixed, uniform, or lognormal), number of shared prefixes and prefix length.

| Field | Value |
|---|---|
| Category / priority / milestone | Benchmarking / Must / M3 |
| Actor | BenchClient |
| Preconditions | - |
| Trigger | md-bench run |
| Inputs | workload TOML |
| Outputs | request list |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-19 BenchClient |
| Interfaces | IF-030 |
| APIs | - |
| Data entities | DM-20 |
| Acceptance criteria | Same seed -> byte-identical request list |
| Depends on | - |
| Business requirements | BR-003 |
| Verified by | TS-048 |

#### FR-049 Concurrency and rate modes

Closed loop with N concurrent users, or open loop with Poisson arrivals at R req/s.

| Field | Value |
|---|---|
| Category / priority / milestone | Benchmarking / Must / M3 |
| Actor | BenchClient |
| Preconditions | - |
| Trigger | - |
| Inputs | - |
| Outputs | - |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-19 BenchClient |
| Interfaces | IF-030 |
| APIs | - |
| Data entities | - |
| Acceptance criteria | Measured arrival rate within 2% of configured |
| Depends on | FR-048 |
| Business requirements | BR-003 |
| Verified by | TS-048 |

#### FR-050 Client-side latency and throughput

Measure per request TTFT, ITL (mean and per-gap), E2E; aggregate p50/p90/p99, output tokens/s, requests/s, goodput under SLO.

| Field | Value |
|---|---|
| Category / priority / milestone | Benchmarking / Must / M3 |
| Actor | BenchClient |
| Preconditions | - |
| Trigger | - |
| Inputs | - |
| Outputs | DM-20 |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-19 BenchClient |
| Interfaces | IF-030 |
| APIs | - |
| Data entities | DM-20 |
| Acceptance criteria | Percentiles match numpy on the exported raw data |
| Depends on | FR-049 |
| Business requirements | BR-003 |
| Verified by | TS-049 |

#### FR-051 GPU utilization sampling

Sample GPU util and memory every 200 ms via NVML (nvidia-smi fallback) during a run.

| Field | Value |
|---|---|
| Category / priority / milestone | Benchmarking / Should / M9 |
| Actor | BenchClient |
| Preconditions | GPU |
| Trigger | - |
| Inputs | - |
| Outputs | gpu samples |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | No GPU -> skipped, recorded |
| Business rules | - |
| Components | C-19 BenchClient |
| Interfaces | - |
| APIs | - |
| Data entities | DM-20 |
| Acceptance criteria | Samples present in result file on GPU runs |
| Depends on | - |
| Business requirements | BR-003 |
| Verified by | TS-053 |

#### FR-052 Export results

Write JSON (summary + metadata: git commit, config, hardware, seed) and CSV (per request).

| Field | Value |
|---|---|
| Category / priority / milestone | Benchmarking / Must / M3 |
| Actor | BenchClient |
| Preconditions | - |
| Trigger | Run end |
| Inputs | - |
| Outputs | files |
| Main workflow | - |
| Alternative workflows | - |
| Failure scenarios | - |
| Business rules | - |
| Components | C-19 BenchClient |
| Interfaces | - |
| APIs | - |
| Data entities | DM-20 |
| Acceptance criteria | Validates against results schema |
| Depends on | FR-050 |
| Business requirements | BR-002, BR-003 |
| Verified by | TS-049 |

## 3. Non-functional requirements

| ID | Category | Class | Requirement | Rationale | Measurement | Target | Verification | Components |
|---|---|---|---|---|---|---|---|---|
| NFR-001 | Performance | proposed_target | Router decision time (IF-006) p99 under 1 ms with 16 workers and 8k-token prompts. | Routing must be negligible vs TTFT (tens to hundreds of ms). | Histogram md_frontend_route_seconds; criterion micro-benchmark. | p99 < 1 ms (proposed; revise after first measurement) | TS-047 | C-05, C-07 |
| NFR-002 | Performance | experimental | Quantify TTFT and ITL overhead added by Mini Dynamo vs calling vLLM directly. | Shows the cost of the orchestration layer. | EXP-02: same workload against sidecar directly and through frontend. | Report the number; no target until measured. | EXP-02 | C-01, C-04, C-10, C-11 |
| NFR-003 | Performance | experimental | Measure throughput scaling from 1 to N workers. | Demonstrates the router does not serialize work. | EXP-04 with mock engine 1,2,4,8 workers. | Report scaling efficiency. | EXP-04 | C-05 |
| NFR-004 | Performance | hard | Queueing delay (frontend admission and worker queue) shall be measured and reported separately from engine time. | Without it, TTFT cannot be explained. | Timing record fields queue_wait_ms, engine_ttft_ms. | Present in every timing record. | TS-045 | C-04, C-12 |
| NFR-005 | Performance | experimental | Measure KV transfer time and bytes per request in disaggregated mode. | Disaggregation only wins when transfer cost < saved interference. | md_worker_kv_transfer_seconds, _bytes. | Report. | EXP-07 | C-16 |
| NFR-006 | Scalability | hard | Support at least 8 workers on one host in mock mode. | Enough to show routing effects. | Integration test with 8 workers. | >= 8 | TS-030 | C-06, C-05 |
| NFR-007 | Scalability | proposed_target | Frontend handles 1000 concurrent streaming requests in mock mode. | Streams are cheap tokio tasks; verify no accidental per-request threads. | EXP-05 closed loop 1000 users. | >= 1000 with error rate 0 | EXP-05 | C-01, C-04 |
| NFR-008 | Reliability | hard | Worker failure detected within lease_ttl_ms (frozen process) or 100 ms (crashed process, connection reset). | Bounded detection time bounds wasted retries. | TS-032, TS-033 | as stated | TS-032 | C-06, C-09 |
| NFR-009 | Reliability | hard | No request may remain non-terminal longer than its deadline + 1 s. | No hung requests, ever. | Chaos test asserts on all records. | 0 violations | TS-034 | C-04 |
| NFR-010 | Reliability | hard | Graceful shutdown completes in-flight requests that finish within grace_ms. | Rolling restarts without errors. | TS-035 | 0 client errors | TS-035 | C-15 |
| NFR-011 | Reliability | hard | After a frontend restart, workers re-register automatically without restart. | Frontend is a single point of failure in v1; recovery must be automatic. | TS-033 | All workers Ready within 6 s | TS-033 | C-15 |
| NFR-012 | Reliability | hard | No leaked queue slots, in-flight counters, routing bookings or KV blocks after cancellations and failures. | Leaks silently destroy capacity over time. | Counters return to baseline after test. | 0 | TS-031 | C-04, C-05, C-12, C-14 |
| NFR-013 | Maintainability | hard | Each component maps to one crate/module listed in components.json crate_module. | Architecture is visible in the code tree. | TS-050 checks paths once code exists. | 100% | TS-050 | - |
| NFR-014 | Maintainability | hard | Every interface has at least one test referencing it. | Contract changes must break a test. | tests/architecture traceability check. | 100% of non-external interfaces | TS-050 | - |
| NFR-015 | Maintainability | hard | Catalog docs and the explorer are generated from data/*.json; CI fails if generated files are stale. | One source of truth. | tools/generate_docs.py --check | clean | TS-050 | - |
| NFR-016 | Observability | hard | Every request-scoped log event carries request_id; worker events also carry worker_id. | Cross-process debugging. | Log lint test. | 100% | TS-045 | C-01, C-04, C-11 |
| NFR-017 | Observability | hard | Metric labels are bounded (no request_id). | Prometheus cardinality. | TS-046 | as stated | TS-046 | C-18 |
| NFR-018 | Portability | hard | All features except real inference work on a CPU-only Linux/macOS machine. | Fast development loop. | CI runs without GPU. | pass | TS-050 | C-14 |
| NFR-019 | Portability | hard | Run on 1 GPU; scale to N GPUs on one host as N workers (one GPU each, CUDA_VISIBLE_DEVICES). | Data parallelism first; tensor parallelism is the engine's concern. | EXP-03 on available hardware. | pass on available GPUs | TS-041 | C-17, C-15 |
| NFR-020 | Portability | hard | Linux x86_64 is the reference platform; docker-compose file for mock topology; config via TOML + MD_* env. | Reproducibility. | Fresh-machine run. | pass | TS-050 | C-21 |
| NFR-021 | Security | hard | Input limits: body <= 1 MiB, prompt <= max_prompt_tokens, 1 <= max_tokens <= max_output_tokens, 0 <= temperature <= 2, 0 < top_p <= 1, 1 <= timeout_ms <= 600000, <= 4 stop strings. | Bound resource use per request. | Validator tests. | all enforced | TS-002 | C-02 |
| NFR-022 | Security | hard | Optional bearer API key on the Gateway; internal planes bind 127.0.0.1 by default and are documented as unauthenticated. | Honest threat model for a learning system. | Config test. | as stated | TS-003 | C-01, C-09, C-11 |
| NFR-023 | Security | hard | No secrets in the repository; HF_TOKEN and API key only from environment. | Basic hygiene. | gitleaks in CI. | 0 findings | TS-050 | C-21 |
| NFR-024 | Determinism | hard | MockEngine output (tokens and step schedule) is deterministic for a given seed and arrival sequence under paused tokio time. | Reproducible experiments and tests. | Golden trace test. | identical | TS-025 | C-14 |

## 4. Business rules

| ID | Name | Conditions | Expected behavior | Exceptions | Requirements | Components |
|---|---|---|---|---|---|---|
| RULE-001 | Frontend admission | in_flight >= max_inflight_frontend (default 4096) | Reject with 429 overloaded, Retry-After: 1. No RequestRecord created. | None. | FR-039, FR-001 | C-04 |
| RULE-002 | Eligible workers | Selecting a worker | Only state Ready, matching role and model, not inhibited. | None (no 'try a Draining worker anyway'). | FR-013, FR-040 | C-05 |
| RULE-003 | Queue limit | Worker queue_depth == max_queue (default 64) | Worker rejects with overloaded (retryable). Frontend retries once on another worker; if all are full, 429. | Requests carrying kv_handle are never re-routed (handle is worker-specific); they fall back per FR-043. | FR-035, FR-017 | C-12, C-04 |
| RULE-004 | Readiness | Worker lifecycle | Ready only after RegisterAck AND successful engine health probe. | None. | FR-021, FR-007 | C-15, C-06 |
| RULE-005 | Cancellation | Client disconnect or explicit cancel | Request becomes Cancelled; never dispatched again; worker releases queue slot or engine slot and KV within one engine step. | A prefill whose KvHandle was already issued is not cancelled; its handle TTL frees it (RULE-013). | FR-010, FR-029, FR-037 | C-04, C-12, C-13 |
| RULE-006 | Timeouts | now >= deadline (arrival + min(timeout_ms, max_timeout_ms); default 60 s) | Request becomes TimedOut; worker cancelled as in RULE-005; client gets 504 or error event. | None. | FR-009, FR-037 | C-04, C-12 |
| RULE-007 | Retry and migration | Attempt fails with a retryable error | If no token delivered: retry on another worker. If tokens delivered: migrate only if migration_limit > 0, sending prompt+generated tokens and reduced max_tokens. Max attempts = 1 + max(1, migration_limit). | Never retry on invalid_request, cancelled, deadline_exceeded, or after Done. | FR-012, FR-028 | C-04 |
| RULE-008 | Cache ownership | Always | KV blocks are owned by the engine that computed them. The frontend index is an advisory hint and never authoritative. | During a KV transfer, blocks are owned by the prefill worker until Release. | FR-016, FR-031, FR-034 | C-07, C-14 |
| RULE-009 | Cache validity | Worker removed, Cleared, or event gap | Drop or mark stale that worker's index entries. A stale hit only costs performance, never correctness. | None. | FR-032, FR-033 | C-07 |
| RULE-010 | Completion | Any terminal event | Exactly one terminal state (Completed, Failed, Cancelled, TimedOut); terminal states are absorbing; routing booking released exactly once. | None. | FR-008, FR-011 | C-04 |
| RULE-011 | Failure reporting | CannotConnect, Disconnected, StreamIncomplete, worker_unavailable | Router inhibits the worker for inhibit_ms (5 s); registry remains authoritative. | overloaded is not a failure: no inhibition. | FR-018, FR-023 | C-05 |
| RULE-012 | Lease | No heartbeat for lease_ttl_ms (3 s) | Unavailable (not routable). After 2 x lease_ttl_ms: removed and KV index dropped. A late heartbeat from an Unavailable worker restores Ready. | Connection loss -> Unavailable immediately. | FR-020, FR-023 | C-06 |
| RULE-013 | KV handle lifetime | Prefill completed | Blocks staged under transfer_id until Release or handle TTL (default 30 s), then freed. | None. | FR-041, FR-042, FR-043 | C-16 |
| RULE-014 | Draining | Worker sent Draining | No new requests routed; existing ones continue. | None. | FR-022, FR-013 | C-05, C-12 |
| RULE-015 | Token ordering | Streaming | Tokens delivered in engine order, each exactly once; migrated attempts never resend tokens the client already has. | None. | FR-027, FR-012, FR-004 | C-04, C-01 |
| RULE-016 | Protocol version | Register or any frame | v must equal frontend's protocol version; mismatch -> RegisterReject / Error{protocol} and close. | None in v1 (no negotiation). | FR-019 | C-09, C-20 |

## 5. Use cases

The use cases are the workflows WF-01..WF-09 (sequence diagrams in [03-architecture.md](03-architecture.md#request-lifecycle)).

| ID | Use case | Requirements |
|---|---|---|
| WF-01 | Normal (non-streaming) inference request | FR-001, FR-002, FR-005, FR-008, FR-011 |
| WF-02 | Streaming inference request | FR-004, FR-027 |
| WF-03 | Request cancellation (client disconnect) | FR-010, FR-029, FR-037 |
| WF-04 | Worker failure during a request | FR-012, FR-018, FR-023 |
| WF-05 | Request timeout | FR-009 |
| WF-06 | Worker registration | FR-019, FR-021, FR-020 |
| WF-07 | Worker graceful shutdown | FR-022 |
| WF-08 | KV-aware routing | FR-016, FR-030, FR-031, FR-032 |
| WF-09 | Disaggregated prefill/decode request | FR-040, FR-041, FR-042, FR-043 |

## 6. Data requirements and state machines

See [06-data-models.md](06-data-models.md).

## 7. Error handling

The error vocabulary is DM-19. Mapping to HTTP: invalid_request 400, overloaded/all busy 429, no_workers 503, deadline_exceeded 504, everything else 500 (or an SSE error event once streaming has started). Retryability rules: RULE-007. Failure analysis: [09-limitations-and-future-scope.md](09-limitations-and-future-scope.md#failure-analysis).

## 8. Assumptions and open questions

| ID | Assumption | Provisional |
|---|---|---|
| A-01 | v1 runs on a single Linux host. Multi-node is a later extension; all network code still uses TCP so moving a worker to another host is a config change. | no |
| A-02 | GPU model, count and memory are unknown at blueprint time. Provisional topology: 1-4 NVIDIA GPUs, >= 16 GB each, PCIe, no NVLink assumed. Replace after OQ-01. | yes |
| A-03 | Reference model for GPU work: a small instruct model that fits one GPU with room for KV cache (e.g. Qwen2.5-0.5B/1.5B-Instruct). Final choice after OQ-01. | yes |
| A-04 | vLLM is the only real engine in v1. SGLang is a later adapter behind the same Engine trait. | no |
| A-05 | One frontend. The registry lives in its memory; there is no etcd/NATS. | no |
| A-06 | Clocks: one host, so absolute deadlines in unix ms are safe. Multi-host needs NTP or relative deadlines. | no |

| ID | Question | Impact | Blocks |
|---|---|---|---|
| OQ-01 | Output of `nvidia-smi`, `nvidia-smi topo -m`, `nproc`, `free -g`, `nvcc --version` on the GPU machine. | Fixes the GPU topology diagram, model choice, worker count for EXP-01..EXP-07. Does not change architecture. | M9 |
| OQ-02 | Which model to standardize on (depends on OQ-01). | Benchmark numbers only. | M9 |
| OQ-03 | Which vLLM version to pin. | IF-014 and IF-022 details (KV event format). | M9 |
| OQ-04 | How to align vLLM's block hashes with Mini Dynamo's: translate in the sidecar from token ids (proposed) or adopt vLLM's hash. | IF-022 contract; FR-030 for vllm mode. | M10 |
| OQ-05 | Is a single frontend acceptable for v1 (no HA)? | Proposed yes; HA is EXT-08. | none |
