<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# ADR-001: Architecture style: multi-process hybrid

**Status:** Accepted &nbsp; **Date:** 2026-11-29

## Context

Mini Dynamo must show real distributed behavior (process boundaries, partial failure, network streaming) but stay small enough to understand. Options: modular monolith, multi-process, distributed services, hybrid.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| Modular monolith (one process) | Simplest; easy debugging. | No partial failure, no serialization, no network: hides the problems the project exists to teach. |
| Multi-process, one process per component | Maximum boundaries. | Router/registry/request manager split across processes adds RPC with no learning value and new consistency problems. |
| Distributed services with etcd/NATS/K8s | Closest to production Dynamo. | Operating infrastructure dominates the effort. |
| Hybrid: modular frontend process + N worker processes + optional engine sidecar | Process boundaries exactly where Dynamo has them (frontend <-> worker <-> engine); internals stay simple function calls. | Frontend is a single point of failure. |

## Decision

Hybrid. md-frontend is a modular monolith (Gateway, RequestManager, Router, Registry, KvIndexer, ControlServer). Each md-worker is a separate process. Real inference runs in a Python md-engine-vllm sidecar per GPU.

## Consequences

- Every cross-process call has an explicit wire contract (IF-010, IF-013, IF-016, IF-019, IF-026).
- Failure testing is real: kill -9 a worker.
- Frontend HA is out of scope (LIM-I03, EXT-08).

## Traceability

- Components: C-01 Gateway, C-04 RequestManager, C-05 Router, C-06 WorkerRegistry, C-11 WorkerServer, C-15 WorkerAgent, C-17 VllmSidecar
- Requirements: BR-001, BR-005, NFR-013
