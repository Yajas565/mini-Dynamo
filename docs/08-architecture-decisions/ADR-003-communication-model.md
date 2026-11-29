<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# ADR-003: Communication: separate planes over TCP with length-prefixed JSON frames

**Status:** Accepted &nbsp; **Date:** 2026-11-29

## Context

Workers and frontend need request streaming, cancellation, registration, heartbeats and KV events. Dynamo uses a request plane (TCP/NATS), an event plane (ZMQ/NATS) and a discovery plane (etcd/K8s).

## Options considered

| Option | Pros | Cons |
|---|---|---|
| gRPC (tonic) with protobuf | Schemas, streaming, codegen. | Hides framing and stream mechanics the project wants to teach; HTTP/2 flow control is a second, invisible backpressure layer. |
| NATS / ZMQ / etcd like Dynamo | Production-like. | Three external systems to run; brokers hide request ownership. |
| Raw TCP + length-prefixed JSON frames (md-protocol crate) | Every byte visible; cancellation = close; same crate on both sides makes contract drift a compile error. | We own framing bugs; JSON is slower (msgpack later). |

## Decision

Raw TCP with u32 length + JSON envelope {v, type, payload}. Request plane: frontend dials worker, one connection per request in v1. Control+event plane: worker dials frontend, one persistent connection. KV transfer: worker-to-worker TCP. Public API: HTTP/SSE.

## Consequences

- Connection-per-request costs a TCP handshake (~tens of us on loopback); measured in EXP-02; pooling is EXT-10.
- Protocol versioning via v field (RULE-016).
- Event plane shares the control connection, so KV events are ordered per worker but heartbeats can queue behind large event batches (batch cap 64).

## Traceability

- Components: C-09 ControlServer, C-10 RequestPlaneClient, C-11 WorkerServer, C-15 WorkerAgent, C-16 KvTransferService, C-20 WireProtocol
- Requirements: FR-010, FR-019, FR-024, FR-031
