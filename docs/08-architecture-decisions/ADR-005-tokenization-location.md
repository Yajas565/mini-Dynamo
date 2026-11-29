<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# ADR-005: Tokenize in the frontend

**Status:** Accepted &nbsp; **Date:** 2026-11-29

## Context

KV-aware routing needs token ids (block hashes) before choosing a worker.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| Tokenize in the worker/engine | Frontend simpler. | Router cannot compute overlap; tokenization twice. |
| Tokenize in the frontend | Matches Dynamo's preprocessor placement; engine receives token ids. | Frontend CPU cost; tokenizer must match the engine exactly. |

## Decision

Frontend tokenizes and computes block hashes; workers and the sidecar receive token ids only.

## Consequences

- Sidecar uses prompt_token_ids, never text.
- TS-005 guards tokenizer parity.

## Traceability

- Components: C-03 Preprocessor, C-05 Router, C-17 VllmSidecar
- Requirements: FR-006, FR-030
