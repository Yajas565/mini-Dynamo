<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# 10 - Implementation Roadmap

Order is set by dependencies and learning value: the smallest end-to-end system first, then process boundaries, then reliability, then the Dynamo-specific ideas. A milestone is done when its tests pass, its demo command works, and you can explain it without notes.

Requirements, interfaces, components and tests per milestone are derived from the `milestone` field of each item, so this page cannot drift from the SRS.

```mermaid
flowchart LR
  M0["M0<br/>Architecture freeze and scaffold"]
  M1["M1<br/>Request model and state machine"]
  M0 --> M1
  M2["M2<br/>In-process pipeline with MockEngine"]
  M1 --> M2
  M3["M3<br/>Metrics, logs, bench client v0"]
  M2 --> M3
  M4["M4<br/>Process boundary: request plane"]
  M3 --> M4
  M5["M5<br/>HTTP Gateway"]
  M4 --> M5
  M6["M6<br/>Registry, heartbeats, multi-worker routing"]
  M5 --> M6
  M7["M7<br/>Admission and backpressure"]
  M6 --> M7
  M8["M8<br/>Cancellation, deadlines, failure handling"]
  M7 --> M8
  M9["M9<br/>Real GPU engine"]
  M8 --> M9
  M10["M10<br/>KV-aware routing"]
  M9 --> M10
  M11["M11<br/>Prefill/decode disaggregation"]
  M10 --> M11
  M12["M12<br/>Report and hardening"]
  M11 --> M12
```

| Milestone | Name | Old ROADMAP.md step | Depends on |
|---|---|---|---|
| M0 | Architecture freeze and scaffold | 0 | - |
| M1 | Request model and state machine | 1 | M0 |
| M2 | In-process pipeline with MockEngine | 2 | M1 |
| M3 | Metrics, logs, bench client v0 | 3 | M2 |
| M4 | Process boundary: request plane | 4 | M3 |
| M5 | HTTP Gateway | 5 | M4 |
| M6 | Registry, heartbeats, multi-worker routing | 6 | M5 |
| M7 | Admission and backpressure | 7 | M6 |
| M8 | Cancellation, deadlines, failure handling | 8, 9 | M7 |
| M9 | Real GPU engine | 11 | M8 |
| M10 | KV-aware routing | 10 | M9 |
| M11 | Prefill/decode disaggregation | 12 | M10 |
| M12 | Report and hardening | 13 | M11 |

## M0 Architecture freeze and scaffold

**Objective.** This blueprint passes its own consistency tests; Cargo workspace with empty crates matching components.

| Aspect | Value |
|---|---|
| Components touched | - |
| Interfaces introduced | - |
| Requirements | - |
| Dependencies | - |
| Tests | TS-050 |
| Experiments | - |
| Acceptance | pytest tests/architecture green, cargo build of empty workspace |
| Learning outcome | Cargo workspaces; why crates mirror components. |
| Rust concepts | cargo workspaces, modules |

## M1 Request model and state machine

**Objective.** DM-02/03/04 as Rust types with an enforced state machine and config loading.

| Aspect | Value |
|---|---|
| Components touched | C-04 RequestManager |
| Interfaces introduced | IF-031 |
| Requirements | FR-008 |
| Dependencies | M0 |
| Tests | TS-007, TS-051 |
| Experiments | - |
| Acceptance | TS-007 property test passes, TS-051 |
| Learning outcome | Requests are state machines with a single owner. |
| Rust concepts | structs, enums, match, Result, ownership, serde |

## M2 In-process pipeline with MockEngine

**Objective.** RequestManager -> AdmissionScheduler -> Engine trait -> MockEngine, streaming tokens back, all in one binary.

| Aspect | Value |
|---|---|
| Components touched | C-01 Gateway, C-04 RequestManager, C-10 RequestPlaneClient, C-11 WorkerServer, C-12 AdmissionScheduler, C-13 EngineAdapter, C-14 MockEngine |
| Interfaces introduced | IF-005, IF-012 |
| Requirements | FR-011, FR-024, FR-025, FR-027 |
| Dependencies | M1 |
| Tests | TS-008, TS-009, TS-025 |
| Experiments | - |
| Acceptance | TS-008, TS-009, TS-025 |
| Learning outcome | Continuous batching, prefill vs decode cost, streaming. |
| Rust concepts | tokio, async/await, mpsc, oneshot, traits, async_trait, Stream |

## M3 Metrics, logs, bench client v0

**Objective.** Measure before optimizing: timing records, /metrics, md-bench closed loop.

| Aspect | Value |
|---|---|
| Components touched | C-01 Gateway, C-04 RequestManager, C-11 WorkerServer, C-15 WorkerAgent, C-18 Metrics, C-19 BenchClient |
| Interfaces introduced | IF-028, IF-029, IF-030 |
| Requirements | FR-044, FR-045, FR-046, FR-048, FR-049, FR-050, FR-052 |
| Dependencies | M2 |
| Tests | TS-045, TS-046, TS-048, TS-049 |
| Experiments | - |
| Acceptance | TS-045, TS-046, TS-048, TS-049 |
| Learning outcome | TTFT, ITL, percentiles, why queueing delay must be separated. |
| Rust concepts | Instant, tracing, histograms |

## M4 Process boundary: request plane

**Objective.** Worker becomes its own process; md-protocol frames over TCP.

| Aspect | Value |
|---|---|
| Components touched | - |
| Interfaces introduced | IF-009, IF-010 |
| Requirements | - |
| Dependencies | M3 |
| Tests | TS-010, TS-011 |
| Experiments | - |
| Acceptance | TS-010, TS-011 |
| Learning outcome | Framing, serialization, who owns a request when the wire is cut. |
| Rust concepts | TcpListener/TcpStream, tokio_util codec, bytes |

## M5 HTTP Gateway

**Objective.** OpenAI /v1/completions with SSE, validation, request ids.

| Aspect | Value |
|---|---|
| Components touched | C-01 Gateway, C-02 RequestValidator, C-03 Preprocessor |
| Interfaces introduced | IF-001, IF-003, IF-004 |
| Requirements | FR-001, FR-002, FR-003, FR-004, FR-005, FR-006 |
| Dependencies | M4 |
| Tests | TS-001, TS-002, TS-003, TS-004 |
| Experiments | - |
| Acceptance | TS-001, TS-002, TS-003, TS-004 |
| Learning outcome | SSE, mapping internal errors to HTTP. |
| Rust concepts | axum, Sse, error enums with thiserror |

## M6 Registry, heartbeats, multi-worker routing

**Objective.** Workers register over the control plane; round_robin and least_loaded policies.

| Aspect | Value |
|---|---|
| Components touched | C-01 Gateway, C-05 Router, C-06 WorkerRegistry, C-09 ControlServer, C-12 AdmissionScheduler, C-13 EngineAdapter, C-15 WorkerAgent |
| Interfaces introduced | IF-002, IF-006, IF-007, IF-016, IF-017 |
| Requirements | FR-007, FR-013, FR-014, FR-015, FR-019, FR-020, FR-021, FR-038, FR-047 |
| Dependencies | M5 |
| Tests | TS-006, TS-012, TS-013, TS-014, TS-015, TS-016, TS-017, TS-021, TS-030 |
| Experiments | - |
| Acceptance | TS-006, TS-012, TS-013, TS-014, TS-015, TS-016, TS-017, TS-021, TS-030 |
| Learning outcome | Membership, leases, stale load information, optimistic booking. |
| Rust concepts | Arc, RwLock, trait objects, tokio::time::pause |

## M7 Admission and backpressure

**Objective.** Bounded queues, in-flight limits, 429/503, saturation behavior.

| Aspect | Value |
|---|---|
| Components touched | C-01 Gateway, C-04 RequestManager, C-05 Router, C-11 WorkerServer, C-12 AdmissionScheduler, C-13 EngineAdapter |
| Interfaces introduced | IF-011, IF-034 |
| Requirements | FR-017, FR-035, FR-036, FR-037, FR-039 |
| Dependencies | M6 |
| Tests | TS-019, TS-022, TS-023, TS-024 |
| Experiments | EXP-04, EXP-05, EXP-08 |
| Acceptance | TS-019, TS-022, TS-023, TS-024, EXP-04, EXP-05, EXP-08 |
| Learning outcome | Queueing theory in practice; why unbounded queues are bugs. |
| Rust concepts | VecDeque, select!, Semaphore |

## M8 Cancellation, deadlines, failure handling

**Objective.** End-to-end cancellation, deadlines, failure detection, retry/migration, graceful drain.

| Aspect | Value |
|---|---|
| Components touched | C-01 Gateway, C-04 RequestManager, C-05 Router, C-06 WorkerRegistry, C-07 KvIndexer, C-09 ControlServer, C-10 RequestPlaneClient, C-11 WorkerServer, C-12 AdmissionScheduler, C-13 EngineAdapter, C-14 MockEngine, C-15 WorkerAgent, C-17 VllmSidecar |
| Interfaces introduced | IF-032, IF-035 |
| Requirements | FR-009, FR-010, FR-012, FR-018, FR-022, FR-023, FR-028, FR-029 |
| Dependencies | M7 |
| Tests | TS-020, TS-026, TS-027, TS-028, TS-029, TS-031, TS-032, TS-033, TS-034, TS-035 |
| Experiments | EXP-09 |
| Acceptance | TS-020, TS-026, TS-027, TS-028, TS-029, TS-031, TS-032, TS-033, TS-034, TS-035, EXP-09 |
| Learning outcome | Partial failure, idempotency before first token, request ownership. |
| Rust concepts | CancellationToken, Drop guards, signal handling |

## M9 Real GPU engine

**Objective.** vLLM sidecar behind the Engine trait; GPU tests; baseline and overhead experiments; calibrate the mock.

| Aspect | Value |
|---|---|
| Components touched | C-13 EngineAdapter, C-17 VllmSidecar, C-19 BenchClient |
| Interfaces introduced | IF-013, IF-014, IF-036, IF-037 |
| Requirements | FR-026, FR-051 |
| Dependencies | M8 |
| Tests | TS-005, TS-040, TS-041, TS-042, TS-053 |
| Experiments | EXP-01, EXP-02, EXP-03 |
| Acceptance | TS-005, TS-040, TS-041, TS-042, EXP-01, EXP-02, EXP-03 |
| Learning outcome | Engine vs orchestrator responsibilities; GPU memory budget. |
| Rust concepts | reqwest streaming, process supervision |

## M10 KV-aware routing

**Objective.** Block hashing, KV events, prefix index, cost-based routing; compare with RR/LL.

| Aspect | Value |
|---|---|
| Components touched | C-03 Preprocessor, C-05 Router, C-06 WorkerRegistry, C-07 KvIndexer, C-09 ControlServer, C-13 EngineAdapter, C-14 MockEngine, C-15 WorkerAgent, C-17 VllmSidecar, C-20 WireProtocol |
| Interfaces introduced | IF-008, IF-018, IF-019, IF-020, IF-021, IF-022 |
| Requirements | FR-016, FR-030, FR-031, FR-032, FR-033, FR-034 |
| Dependencies | M9 |
| Tests | TS-018, TS-036, TS-037, TS-038, TS-039, TS-043, TS-047, TS-052 |
| Experiments | EXP-06 |
| Acceptance | TS-018, TS-036, TS-037, TS-038, TS-039, TS-043, TS-047, TS-052, EXP-06 |
| Learning outcome | Cache-aware placement and its load-balance trade-off. |
| Rust concepts | HashMap/trie, actor pattern |

## M11 Prefill/decode disaggregation

**Objective.** Prefill and decode pools, KvHandle, KV pull transfer (mock bytes), fallback.

| Aspect | Value |
|---|---|
| Components touched | C-05 Router, C-08 PrefillRouter, C-10 RequestPlaneClient, C-11 WorkerServer, C-14 MockEngine, C-15 WorkerAgent, C-16 KvTransferService |
| Interfaces introduced | IF-023, IF-024, IF-025, IF-026, IF-027 |
| Requirements | FR-040, FR-041, FR-042, FR-043 |
| Dependencies | M10 |
| Tests | TS-044 |
| Experiments | EXP-07 |
| Acceptance | TS-044, EXP-07 |
| Learning outcome | When disaggregation wins and what transfer costs. |
| Rust concepts | bytes, zero-copy-ish IO |

## M12 Report and hardening

**Objective.** Benchmark report, chaos demo video, README results, stretch: KV offload tier.

| Aspect | Value |
|---|---|
| Components touched | - |
| Interfaces introduced | - |
| Requirements | - |
| Dependencies | M11 |
| Tests | - |
| Experiments | - |
| Acceptance | All EXP reports published with metadata |
| Learning outcome | Communicating systems results honestly. |
| Rust concepts | - |

## Architecture freeze checklist

Decisions to approve before M1 coding starts. Change any of them only through the impact process in [05-interface-catalog.md](05-interface-catalog.md#versioning-and-change-rules).

| Decision | Status | Needs approval | Reason | If changed | Components | Interfaces | Tests |
|---|---|---|---|---|---|---|---|
| Project scope (v1 = M0-M11) | Proposed | yes | Everything else depends on it. | Roadmap and requirement priorities change. | - | - | - |
| Architecture style (ADR-001) | Accepted | yes | Process boundaries define contracts. | Rewrite of wire contracts. | C-01, C-11, C-15 | IF-010, IF-016 | TS-011, TS-012 |
| Component responsibilities (components.json) | Proposed | yes | Single owner per concern. | Run impact analysis. | - | - | TS-050 |
| Communication protocol and framing (ADR-003) | Accepted | yes | Both processes depend on it. | Protocol version bump. | C-20 | IF-010, IF-016, IF-019, IF-026 | TS-010, TS-011 |
| Foundational interface contracts IF-005, IF-006, IF-009, IF-010, IF-012, IF-016 | Proposed | yes | Marked stability=foundational. | Contract tests and dependent components change. | C-04, C-05, C-10, C-11, C-13, C-15 | IF-005, IF-006, IF-009, IF-010, IF-012, IF-016 | TS-008, TS-011, TS-012 |
| Request state machine (SM-REQ) | Proposed | yes | Error handling depends on it. | TS-007 and RequestManager. | C-04 | IF-005 | TS-007 |
| Worker state machine (SM-WORKER) | Proposed | yes | Routing eligibility depends on it. | Registry and Router. | C-06, C-05, C-15 | IF-016, IF-017 | TS-013, TS-015 |
| Data ownership (one writer per entity) | Proposed | yes | Prevents shared-mutable-state bugs. | Concurrency design. | - | - | TS-050 |
| Inference backend (ADR-002) | Accepted | no | - | Engine trait. | C-13, C-14, C-17 | IF-012, IF-013 | TS-008 |
| GPU resource model (one worker per GPU) | Provisional (OQ-01) | yes | Depends on real hardware. | L8 diagram, NFR-019. | C-15, C-17 | IF-013 | TS-041 |
| Error vocabulary (DM-19) | Proposed | yes | Retry logic keys on codes. | RULE-007 and all error mapping. | C-04, C-11, C-13 | IF-010 | TS-028 |
| Core NFR targets (NFR-008, -009, -012) | Proposed | yes | Define 'done' for reliability. | Test thresholds. | - | - | TS-031, TS-032, TS-034 |

## Change-impact analysis

```bash
python3 tools/impact.py IF-010      # or C-05, FR-016, DM-10 ...
```

It prints every component, requirement, test, workflow, ADR and document section reachable from the changed item. The explorer shows the same thing when you click an item.
