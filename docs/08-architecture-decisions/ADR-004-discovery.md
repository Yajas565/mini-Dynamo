<!-- GENERATED FILE: edit docs/architecture-explorer/data/*.json and run `python3 tools/generate_docs.py` -->

# ADR-004: Discovery: in-frontend registry with heartbeat leases instead of etcd

**Status:** Accepted &nbsp; **Date:** 2026-11-29

## Context

Dynamo uses etcd leases (or Kubernetes) so many frontends can watch membership.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| etcd | Real leases; multi-frontend. | Extra system; hides the lease logic. |
| Static config file | Trivial. | No dynamic membership, no failure detection. |
| Workers register with the frontend over a control connection | Lease logic is our code and testable with paused time; connection loss gives instant failure detection. | Couples membership to one frontend. |

## Decision

Workers register with the frontend's ControlServer; lease = heartbeat TTL; connection loss = immediate Unavailable. Behind a Discovery-like trait so etcd can replace it (EXT-08).

## Consequences

- Frontend restart loses membership until workers reconnect (NFR-011).

## Traceability

- Components: C-06 WorkerRegistry, C-09 ControlServer, C-15 WorkerAgent
- Requirements: FR-019, FR-020, FR-023
