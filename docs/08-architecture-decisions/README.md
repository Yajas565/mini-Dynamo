<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# 08 - Architecture Decision Records

Format: context, options considered, decision, consequences. Status values: Proposed, Accepted, Superseded.

| ADR | Title | Status | Affects |
|---|---|---|---|
| [ADR-001](ADR-001-architecture-style.md) | Architecture style: multi-process hybrid | Accepted | C-01, C-04, C-05, C-06, C-11, C-15, C-17 |
| [ADR-002](ADR-002-inference-backend.md) | Inference backend: Engine trait with MockEngine first, vLLM sidecar for GPUs | Accepted | C-13, C-14, C-17 |
| [ADR-003](ADR-003-communication-model.md) | Communication: separate planes over TCP with length-prefixed JSON frames | Accepted | C-09, C-10, C-11, C-15, C-16, C-20 |
| [ADR-004](ADR-004-discovery.md) | Discovery: in-frontend registry with heartbeat leases instead of etcd | Accepted | C-06, C-09, C-15 |
| [ADR-005](ADR-005-tokenization-location.md) | Tokenize in the frontend | Accepted | C-03, C-05, C-17 |
