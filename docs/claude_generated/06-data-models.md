<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# 06 - Data Models

Each entity has exactly one owner (the only component allowed to mutate it). Logical KV metadata (DM-13, DM-14, DM-15) is distinct from real GPU KV memory, which in vllm mode is owned by vLLM and never seen by Mini Dynamo.

## Ownership overview

```mermaid
flowchart LR
  subgraph G0["Owners"]
    C_01["C-01<br/>Gateway"]
    C_04["C-04<br/>RequestManager"]
    C_05["C-05<br/>Router"]
    C_06["C-06<br/>WorkerRegistry"]
    C_07["C-07<br/>KvIndexer"]
    C_12["C-12<br/>AdmissionScheduler"]
    C_14["C-14<br/>MockEngine"]
    C_15["C-15<br/>WorkerAgent"]
    C_16["C-16<br/>KvTransferService"]
    C_19["C-19<br/>BenchClient"]
    C_20["C-20<br/>WireProtocol"]
  end
  subgraph G1["Entities"]
    DM_01[("DM-01<br/>CompletionRequest")]
    DM_02[("DM-02<br/>PreprocessedRequest")]
    DM_03[("DM-03<br/>RequestRecord")]
    DM_05[("DM-05<br/>WorkerRegistration")]
    DM_06[("DM-06<br/>WorkerRecord")]
    DM_08[("DM-08<br/>LoadReport")]
    DM_09[("DM-09<br/>RoutingDecision")]
    DM_10[("DM-10<br/>GenerateRequest")]
    DM_11[("DM-11<br/>ResponseFrame / TokenChunk")]
    DM_12[("DM-12<br/>WorkItem (QueueEntry)")]
    DM_13[("DM-13<br/>KvEvent")]
    DM_14[("DM-14<br/>KvBlockMeta")]
    DM_15[("DM-15<br/>OverlapScores")]
    DM_16[("DM-16<br/>KvHandle (KvTransfer)")]
    DM_17[("DM-17<br/>MetricsRecord (RequestTiming)")]
    DM_18[("DM-18<br/>Frame")]
    DM_19[("DM-19<br/>ErrorInfo")]
    DM_20[("DM-20<br/>BenchResult")]
  end
  C_01 -- owns --> DM_01
  C_04 -- owns --> DM_02
  C_04 -- owns --> DM_03
  C_15 -- owns --> DM_05
  C_06 -- owns --> DM_06
  C_15 -- owns --> DM_08
  C_05 -- owns --> DM_09
  C_20 -- owns --> DM_10
  C_20 -- owns --> DM_11
  C_12 -- owns --> DM_12
  C_14 -- owns --> DM_14
  C_07 -- owns --> DM_15
  C_16 -- owns --> DM_16
  C_04 -- owns --> DM_17
  C_20 -- owns --> DM_18
  C_20 -- owns --> DM_19
  C_19 -- owns --> DM_20
```

| ID | Entity | Owner | Purpose | Interfaces |
|---|---|---|---|---|
| DM-01 | CompletionRequest | C-01 Gateway | Public API body (OpenAI /v1/completions subset). | IF-001, IF-003, IF-030 |
| DM-02 | PreprocessedRequest | C-04 RequestManager | Internal request after validation and tokenization; the unit the RequestManager owns. | IF-004, IF-005, IF-023 |
| DM-03 | RequestRecord | C-04 RequestManager | Mutable lifecycle record. Single writer: RequestManager. | IF-005, IF-032 |
| DM-04 | RequestState | C-04 RequestManager | Request state enum (see state machine SM-REQ). | - |
| DM-05 | WorkerRegistration | C-15 WorkerAgent | What a worker announces about itself. | IF-016, IF-017 |
| DM-06 | WorkerRecord | C-06 WorkerRegistry | Registry's view of a worker. | IF-007, IF-017, IF-002 |
| DM-07 | WorkerState | C-06 WorkerRegistry | Worker state enum (see SM-WORKER). | - |
| DM-08 | LoadReport | C-15 WorkerAgent | Heartbeat payload. | IF-016, IF-034, IF-007 |
| DM-09 | RoutingDecision | C-05 Router | Result of routing plus the optimistic booking to release later. | IF-006, IF-024 |
| DM-10 | GenerateRequest | C-20 WireProtocol | Wire request on the request plane. | IF-009, IF-010, IF-025 |
| DM-11 | ResponseFrame / TokenChunk | C-20 WireProtocol | Wire responses on the request plane. | IF-010, IF-009, IF-005, IF-012 |
| DM-12 | WorkItem (QueueEntry) | C-12 AdmissionScheduler | Worker-side queued request. | IF-011 |
| DM-13 | KvEvent | C-13 EngineAdapter | Change to an engine's resident KV blocks. | IF-018, IF-019, IF-020, IF-022 |
| DM-14 | KvBlockMeta | C-14 MockEngine | MockEngine's per-block bookkeeping (logical metadata, not GPU memory). | IF-027 |
| DM-15 | OverlapScores | C-07 KvIndexer | Prefix-match result per worker. | IF-008 |
| DM-16 | KvHandle (KvTransfer) | C-16 KvTransferService | Reference to KV blocks staged on a prefill worker. | IF-023, IF-025, IF-026, IF-027 |
| DM-17 | MetricsRecord (RequestTiming) | C-04 RequestManager | One line per finished request for analysis. | IF-028 |
| DM-18 | Frame | C-20 WireProtocol | Envelope for all internal TCP planes. | IF-010, IF-016, IF-019, IF-026 |
| DM-19 | ErrorInfo | C-20 WireProtocol | Error vocabulary shared by all layers. | IF-001, IF-010 |
| DM-20 | BenchResult | C-19 BenchClient | Benchmark output. | IF-030 |

## DM-01 CompletionRequest

Public API body (OpenAI /v1/completions subset).

**Owner:** C-01 Gateway. **Lifecycle:** Parsed per HTTP request; dropped after preprocessing.

**Used by:** C-01 Gateway, C-02 RequestValidator, C-19 BenchClient. **Interfaces:** IF-001, IF-003, IF-030

| Field | Type | Required | Validation |
|---|---|---|---|
| model | string | yes | == served model id |
| prompt | string | yes | non-empty; tokenized length <= max_prompt_tokens |
| max_tokens | u32 | no | 1..=max_output_tokens, default 128 |
| temperature | f32 | no | 0..=2, default 1.0 |
| top_p | f32 | no | (0,1] |
| stop | string \| [string] | no | <= 4 entries |
| stream | bool | no | default false |
| seed | u64 | no | - |
| timeout_ms | u32 | no | 1..=600000 (Mini Dynamo extension) |
| ignore_eos | bool | no | benchmark extension |

## DM-02 PreprocessedRequest

Internal request after validation and tokenization; the unit the RequestManager owns.

**Owner:** C-04 RequestManager. **Lifecycle:** Created by Gateway; immutable; lives until terminal state.

**Used by:** C-01 Gateway, C-03 Preprocessor, C-04 RequestManager, C-05 Router, C-08 PrefillRouter. **Interfaces:** IF-004, IF-005, IF-023

| Field | Type | Required | Validation |
|---|---|---|---|
| request_id | RequestId (UUIDv7) | yes | unique |
| arrival | Instant + SystemTime | yes | - |
| deadline | Instant | yes | > arrival |
| token_ids | Vec<u32> | yes | non-empty |
| block_hashes | Vec<u64> | yes | len == token_ids.len() / kv_block_size |
| sampling | SamplingParams {temperature, top_p, seed} | yes | - |
| max_tokens | u32 | yes | - |
| stop | Vec<String> | no | - |
| stream | bool | yes | - |

## DM-03 RequestRecord

Mutable lifecycle record. Single writer: RequestManager.

**Owner:** C-04 RequestManager. **Lifecycle:** Created at admission; removed after terminal state + timing record emitted.

**Used by:** C-04 RequestManager. **Interfaces:** IF-005, IF-032

| Field | Type | Required | Validation |
|---|---|---|---|
| request_id | RequestId | yes | - |
| state | RequestState (DM-04) | yes | transitions per state machine |
| attempts | Vec<Attempt {n, worker_id, started, error}> | yes | len <= 1 + migration_limit |
| tokens_delivered | u32 | yes | monotonic |
| generated_token_ids | Vec<u32> | yes | used for migration replay |
| cancel | CancellationToken | yes | - |
| booking | Option<RoutingDecision> | no | released exactly once |

## DM-04 RequestState

Request state enum (see state machine SM-REQ).

**Owner:** C-04 RequestManager. **Lifecycle:** Field of DM-03.

**Used by:** C-04 RequestManager. **Interfaces:** -

| Field | Type | Required | Validation |
|---|---|---|---|
| variant | enum | yes | Created \| Queued \| Prefilling \| Dispatched \| Streaming \| Retrying \| Completed \| Failed \| Cancelled \| TimedOut |

## DM-05 WorkerRegistration

What a worker announces about itself.

**Owner:** C-15 WorkerAgent. **Lifecycle:** Sent on every (re)connect.

**Used by:** C-15 WorkerAgent, C-09 ControlServer, C-06 WorkerRegistry. **Interfaces:** IF-016, IF-017

| Field | Type | Required | Validation |
|---|---|---|---|
| worker_id | string | yes | stable across restarts of the same process slot, e.g. host:port |
| protocol_version | u16 | yes | == 1 |
| role | aggregated \| prefill \| decode | yes | - |
| model | string | yes | - |
| request_addr | SocketAddr | yes | - |
| kv_transfer_addr | SocketAddr | no | required when role = prefill |
| kv_block_size | u32 | yes | == frontend kv_block_size |
| kv_capacity_blocks | u32 | yes | > 0 |
| engine | mock \| vllm | yes | - |
| gpu | Option<{index, name, memory_mib}> | no | - |

## DM-06 WorkerRecord

Registry's view of a worker.

**Owner:** C-06 WorkerRegistry. **Lifecycle:** Created on Register; removed on Deregister or 2x lease expiry.

**Used by:** C-06 WorkerRegistry, C-05 Router, C-01 Gateway. **Interfaces:** IF-007, IF-017, IF-002

| Field | Type | Required | Validation |
|---|---|---|---|
| registration | WorkerRegistration (DM-05) | yes | - |
| state | WorkerState (DM-07) | yes | - |
| lease_expires | Instant | yes | - |
| last_load | LoadReport (DM-08) | yes | - |
| booked_since_heartbeat | {active: u32, prefill_tokens: u64} | yes | reset on heartbeat |

## DM-07 WorkerState

Worker state enum (see SM-WORKER).

**Owner:** C-06 WorkerRegistry. **Lifecycle:** Field of DM-06 (the frontend's view). The WorkerAgent tracks its own lifecycle in a private field of the same type; the two views converge through IF-016 messages and may briefly disagree (e.g. frontend sees Unavailable while the worker is Ready but partitioned).

**Used by:** C-06 WorkerRegistry, C-15 WorkerAgent. **Interfaces:** -

| Field | Type | Required | Validation |
|---|---|---|---|
| variant | enum | yes | Starting \| Registering \| Ready \| Draining \| Unavailable \| Failed \| Stopped |

## DM-08 LoadReport

Heartbeat payload.

**Owner:** C-15 WorkerAgent. **Lifecycle:** Snapshot every heartbeat_ms.

**Used by:** C-15 WorkerAgent, C-12 AdmissionScheduler, C-06 WorkerRegistry, C-05 Router. **Interfaces:** IF-016, IF-034, IF-007

| Field | Type | Required | Validation |
|---|---|---|---|
| seq | u64 | yes | monotonic |
| queue_depth | u32 | yes | - |
| in_flight | u32 | yes | - |
| kv_blocks_used | u32 | yes | <= kv_capacity_blocks |
| active_prefill_tokens | u64 | yes | - |
| active_decode_blocks | u64 | yes | - |
| completed_total | u64 | yes | - |

## DM-09 RoutingDecision

Result of routing plus the optimistic booking to release later.

**Owner:** C-05 Router. **Lifecycle:** Created by Router; held in RequestRecord; released on terminal state (Drop guard).

**Used by:** C-05 Router, C-04 RequestManager. **Interfaces:** IF-006, IF-024

| Field | Type | Required | Validation |
|---|---|---|---|
| worker_id | string | yes | - |
| addr | SocketAddr | yes | - |
| policy | round_robin \| least_loaded \| kv_aware | yes | - |
| overlap_blocks | u32 | no | kv_aware only |
| cost | f64 | no | kv_aware/least_loaded |
| decided_at | Instant | yes | - |

## DM-10 GenerateRequest

Wire request on the request plane.

**Owner:** C-20 WireProtocol. **Lifecycle:** One per attempt.

**Used by:** C-10 RequestPlaneClient, C-11 WorkerServer, C-04 RequestManager. **Interfaces:** IF-009, IF-010, IF-025

| Field | Type | Required | Validation |
|---|---|---|---|
| request_id | string | yes | - |
| attempt | u32 | yes | >= 1 |
| phase | aggregated \| prefill \| decode | yes | must match worker role |
| token_ids | [u32] | yes | prompt + continuation tokens on migration |
| max_tokens | u32 | yes | reduced by tokens already generated |
| sampling | object | yes | - |
| stop | [string] | no | - |
| deadline_unix_ms | u64 | yes | absolute wall clock (hosts must be NTP-synced; v1 is single host) |
| kv_handle | KvHandle (DM-16) | no | decode phase only |

## DM-11 ResponseFrame / TokenChunk

Wire responses on the request plane.

**Owner:** C-20 WireProtocol. **Lifecycle:** Streamed.

**Used by:** C-11 WorkerServer, C-10 RequestPlaneClient, C-04 RequestManager, C-01 Gateway. **Interfaces:** IF-010, IF-009, IF-005, IF-012

| Field | Type | Required | Validation |
|---|---|---|---|
| type | accepted \| token \| done \| error | yes | - |
| index | u32 | no | token: strictly increasing from 0 |
| token_ids | [u32] | no | token: non-empty |
| finish_reason | stop \| length | no | done |
| usage | {prompt_tokens, completion_tokens, cached_tokens} | no | done |
| worker_timing | {queue_wait_ms, engine_ttft_ms} | no | done (feeds DM-17) |
| kv_handle | KvHandle | no | done on prefill phase |
| error | ErrorInfo (DM-19) | no | error |

## DM-12 WorkItem (QueueEntry)

Worker-side queued request.

**Owner:** C-12 AdmissionScheduler. **Lifecycle:** Enqueued -> dispatched or dropped (cancel/deadline).

**Used by:** C-12 AdmissionScheduler, C-11 WorkerServer. **Interfaces:** IF-011

| Field | Type | Required | Validation |
|---|---|---|---|
| request | GenerateRequest | yes | - |
| enqueued_at | Instant | yes | - |
| cancel | CancellationToken | yes | - |
| reply | mpsc::Sender<EngineOutput> | yes | - |

## DM-13 KvEvent

Change to an engine's resident KV blocks.

**Owner:** C-13 EngineAdapter. **Lifecycle:** Emitted, forwarded, applied, discarded.

**Used by:** C-13 EngineAdapter, C-14 MockEngine, C-15 WorkerAgent, C-09 ControlServer, C-07 KvIndexer, C-17 VllmSidecar. **Interfaces:** IF-018, IF-019, IF-020, IF-022

| Field | Type | Required | Validation |
|---|---|---|---|
| event_id | u64 | yes | strictly increasing per worker |
| data | Stored{parent_hash, blocks} \| Removed{blocks} \| Cleared | yes | - |

## DM-14 KvBlockMeta

MockEngine's per-block bookkeeping (logical metadata, not GPU memory).

**Owner:** C-14 MockEngine. **Lifecycle:** Free -> Active(refcount>0) -> Cached(refcount=0, LRU) -> Free(evicted).

**Used by:** C-14 MockEngine, C-16 KvTransferService. **Interfaces:** IF-027

| Field | Type | Required | Validation |
|---|---|---|---|
| block_id | u32 | yes | < capacity |
| block_hash | Option<u64> | no | set when block full |
| ref_count | u32 | yes | - |
| last_used | u64 (step counter) | yes | - |
| staged_for | Option<TransferId> | no | prefill role |

## DM-15 OverlapScores

Prefix-match result per worker.

**Owner:** C-07 KvIndexer. **Lifecycle:** Per routing query.

**Used by:** C-07 KvIndexer, C-05 Router. **Interfaces:** IF-008

| Field | Type | Required | Validation |
|---|---|---|---|
| scores | HashMap<WorkerId, u32> | yes | value <= query length |

## DM-16 KvHandle (KvTransfer)

Reference to KV blocks staged on a prefill worker.

**Owner:** C-16 KvTransferService. **Lifecycle:** Issued at prefill Done; Pending -> Pulling -> Released | Expired | Failed.

**Used by:** C-16 KvTransferService, C-08 PrefillRouter, C-14 MockEngine, C-10 RequestPlaneClient. **Interfaces:** IF-023, IF-025, IF-026, IF-027

| Field | Type | Required | Validation |
|---|---|---|---|
| transfer_id | UUID | yes | - |
| source_worker_id | string | yes | - |
| source_addr | SocketAddr | yes | - |
| block_hashes | [u64] | yes | - |
| num_tokens | u32 | yes | - |
| first_token_id | u32 | yes | the token prefill produced |
| expires_unix_ms | u64 | yes | - |

## DM-17 MetricsRecord (RequestTiming)

One line per finished request for analysis.

**Owner:** C-04 RequestManager. **Lifecycle:** Emitted at terminal state to log/metrics.

**Used by:** C-04 RequestManager, C-18 Metrics. **Interfaces:** IF-028

| Field | Type | Required | Validation |
|---|---|---|---|
| request_id | string | yes | - |
| outcome | RequestState terminal | yes | - |
| arrival_ms, dispatched_ms, first_token_ms, last_token_ms | u64 relative to arrival | yes | - |
| queue_wait_ms, engine_ttft_ms | u64 | no | - |
| prompt_tokens, completion_tokens, cached_tokens | u32 | yes | - |
| worker_id, attempts, policy, overlap_blocks | mixed | yes | - |

## DM-18 Frame

Envelope for all internal TCP planes.

**Owner:** C-20 WireProtocol. **Lifecycle:** Per message.

**Used by:** C-20 WireProtocol, C-10 RequestPlaneClient, C-11 WorkerServer, C-09 ControlServer, C-15 WorkerAgent, C-16 KvTransferService. **Interfaces:** IF-010, IF-016, IF-019, IF-026

| Field | Type | Required | Validation |
|---|---|---|---|
| length | u32 big-endian prefix | yes | <= 16 MiB |
| v | u16 | yes | == 1 |
| type | string | yes | known message type |
| payload | object | yes | per type |

## DM-19 ErrorInfo

Error vocabulary shared by all layers.

**Owner:** C-20 WireProtocol. **Lifecycle:** Per error.

**Used by:** C-01 Gateway, C-04 RequestManager, C-10 RequestPlaneClient, C-11 WorkerServer, C-13 EngineAdapter. **Interfaces:** IF-001, IF-010

| Field | Type | Required | Validation |
|---|---|---|---|
| code | invalid_request \| overloaded \| no_workers \| worker_unavailable \| wrong_role \| deadline_exceeded \| cancelled \| engine_error \| oom \| engine_dead \| worker_failed \| kv_handle_expired \| protocol \| internal | yes | - |
| message | string | yes | no secrets |
| retryable | bool | yes | - |

## DM-20 BenchResult

Benchmark output.

**Owner:** C-19 BenchClient. **Lifecycle:** Written at run end.

**Used by:** C-19 BenchClient. **Interfaces:** IF-030

| Field | Type | Required | Validation |
|---|---|---|---|
| meta | {git_commit, started, config, workload, seed, hardware} | yes | - |
| summary | {ttft, itl, e2e: {p50,p90,p99,mean}, output_tok_s, req_s, error_rate, goodput} | yes | - |
| requests | [per-request rows] | yes | also CSV |
| gpu_samples | [{t, gpu, util, mem_used}] | no | - |

## State machines

### SM-REQ Request state machine (DM-04)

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

| From | To | On |
|---|---|---|
| Created | Queued | admitted (RULE-001) |
| Created | Failed | admission rejected (no record kept; logged) |
| Queued | Prefilling | disagg path chosen (FR-041) |
| Queued | Dispatched | routed + request sent |
| Prefilling | Dispatched | KvHandle received or local fallback; decode sent |
| Dispatched | Streaming | first token |
| Dispatched | Retrying | retryable error before first token |
| Streaming | Retrying | worker failure and migration_limit > 0 |
| Retrying | Dispatched | re-routed |
| Streaming | Completed | Done |
| Dispatched | Completed | Done with zero tokens (max_tokens hit by stop at once) |
| *non-terminal | Cancelled | client disconnect |
| *non-terminal | TimedOut | deadline |
| *non-terminal | Failed | non-retryable error or retries exhausted |

**Invalid transitions (must be rejected and logged as bugs):**

- Any transition out of a terminal state
- Streaming -> Dispatched (must pass through Retrying)
- Queued -> Streaming
- Completed twice

### SM-WORKER Worker state machine (DM-07)

```mermaid
stateDiagram-v2
  [*] --> Starting
  Starting --> Registering: engine health probe OK
  Starting --> Failed: engine failed to start
  Registering --> Ready: RegisterAck
  Registering --> Failed: RegisterReject
  Ready --> Draining: SIGTERM
  Ready --> Unavailable: lease expiry or connection lost
  Unavailable --> Ready: heartbeat resumes / re-register
  Unavailable --> Stopped: 2x lease expiry: removed from registry
  Ready --> Failed: 3 failed health probes
  Draining --> Stopped: in-flight == 0 or grace elapsed; Deregister
  Failed --> Stopped: Deregister + exit 1
  Stopped --> [*]
```

| From | To | On |
|---|---|---|
| Starting | Registering | engine health probe OK |
| Starting | Failed | engine failed to start |
| Registering | Ready | RegisterAck |
| Registering | Failed | RegisterReject |
| Ready | Draining | SIGTERM |
| Ready | Unavailable | lease expiry or connection lost (frontend view) |
| Unavailable | Ready | heartbeat resumes / re-register |
| Unavailable | Stopped | 2x lease expiry: removed from registry (frontend view) |
| Ready | Failed | 3 failed health probes |
| Draining | Stopped | in-flight == 0 or grace elapsed; Deregister |
| Failed | Stopped | Deregister + exit 1 |

**Invalid transitions (must be rejected and logged as bugs):**

- Draining -> Ready
- Stopped -> anything

**Effect on routing:**

| State | Routing |
|---|---|
| Ready | routable |
| Draining | not routable; finishes in-flight |
| Unavailable | not routable; in-flight attempts will fail and be retried |
| Starting | unknown to frontend |
| Registering | not routable |
| Failed | not routable |
| Stopped | removed |

### SM-KV KV block state (MockEngine) (DM-14)

```mermaid
stateDiagram-v2
  [*] --> Free
  Free --> Active: allocated to a running request
  Cached --> Active: prefix hit
  Active --> Cached: ref_count -> 0 and block full
  Active --> Free: ref_count -> 0 and block partial
  Cached --> Free: LRU eviction
  Active --> Staged: prefill finished in prefill role
  Staged --> Cached: Release or TTL
```

| From | To | On |
|---|---|---|
| Free | Active | allocated to a running request |
| Cached | Active | prefix hit (ref_count++) |
| Active | Cached | ref_count -> 0 and block full (emits nothing; still resident) |
| Active | Free | ref_count -> 0 and block partial |
| Cached | Free | LRU eviction (emits Removed) |
| Active | Staged | prefill finished in prefill role (held for transfer) |
| Staged | Cached | Release or TTL |

Stored is emitted when a block becomes full (hash known). This is logical metadata; with vLLM the real blocks live in GPU memory managed by vLLM and Mini Dynamo only sees events.

### SM-XFER KV transfer state (DM-16)

```mermaid
stateDiagram-v2
  [*] --> Pending
  Pending --> Pulling: Pull received
  Pulling --> Released: Release received
  Pending --> Expired: TTL
  Pulling --> Failed: connection lost
  Failed --> Expired: TTL
  Released --> [*]
  Expired --> [*]
```

| From | To | On |
|---|---|---|
| Pending | Pulling | Pull received |
| Pulling | Released | Release received |
| Pending | Expired | TTL |
| Pulling | Failed | connection lost |
| Failed | Expired | TTL (blocks freed) |

**Invalid transitions (must be rejected and logged as bugs):**

- Released -> Pulling

