<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# ADR-002: Inference backend: Engine trait with MockEngine first, vLLM sidecar for GPUs

**Status:** Accepted &nbsp; **Date:** 2026-11-29

## Context

Mini Dynamo orchestrates; it should not reimplement model execution. But a GPU-only workflow makes iteration slow and tests non-deterministic.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| vLLM only | Real numbers from day one. | Needs GPU for every test; nondeterministic timing; slow startup. |
| SGLang | Strong prefix caching; bootstrap-based disagg. | Same GPU constraints; vLLM more common in job descriptions; can be added later behind the trait. |
| Custom minimal engine (e.g. candle) | Full control, Rust. | Reimplements the engine (paged attention, batching): a different project. |
| Engine trait + MockEngine + vLLM sidecar | All distributed logic testable on CPU with virtual time; vLLM gives credibility; same interfaces. | Mock must be calibrated (EXP-03) or results mislead. |

## Decision

trait Engine (IF-012) with MockEngine (deterministic, continuous batching + paged KV simulation, like Dynamo's mocker) and RemoteVllmEngine talking to a Python sidecar over loopback HTTP/NDJSON (IF-013).

## Consequences

- Responsibility split: Mini Dynamo = admission, routing, lifecycle, KV metadata; vLLM = batching, paged attention, real KV memory, CUDA.
- Python is confined to one small process.
- Real GPU-to-GPU KV transfer is not implemented in v1 (LIM-T03).

## Traceability

- Components: C-13 EngineAdapter, C-14 MockEngine, C-17 VllmSidecar
- Requirements: BR-006, FR-024, FR-025, FR-026
