# 11 - Architecture Validation Report

Status of the blueprint against the blueprint's own acceptance criteria. The automated part is regenerated from the data model and enforced by `tests/architecture`; the manual part records reasoning that a script cannot check.

## 1. Automated consistency checks

<!-- GENERATED:validation_checks -->
| Check | Result |
|---|---|
| Components (internal / external) | 21 / 4 |
| Interfaces | 35 |
| Business / functional / non-functional requirements | 7 / 52 / 24 |
| Business rules | 16 |
| Data entities / state machines | 20 / 4 |
| Workflows / failure modes | 9 / 13 |
| Tests / experiments | 53 / 9 |
| Dangling references | none |
| Workflow steps whose endpoints do not match their interface | none |
| Entities without exactly one owner | none |

| Check | Result |
|---|---|
| Functional requirements with no test | none |
| Functional requirements with no component | none |
| Components with no requirement (no clear purpose) | none |
| Internal interfaces with no test | none |
| Interfaces not used by any requirement or workflow | none |
| NFRs with neither a test nor an experiment | none |
<!-- /GENERATED:validation_checks -->

These run as tests (`python3 -m pytest tests/architecture`), together with: JSON Schema validation of every data file, referential integrity of all IDs, state-machine closure (every state reachable, terminal states absorbing), generated docs up to date, and (when `DYNAMO_SRC` is set) existence of every cited NVIDIA Dynamo path.

## 2. Manual review

| Area | Finding | Status |
|---|---|---|
| Requirement completeness | All 18 candidate capabilities from the blueprint are covered by FRs; every FR has acceptance criteria, components, interfaces and at least one test. | Pass |
| Interface consistency | Every cross-process interface uses the one framing (DM-18) and one error vocabulary (DM-19). Error codes that trigger retry (RULE-007) are the same codes the worker emits (IF-010) and the same ones that trigger inhibition (RULE-011), except `overloaded`, which deliberately retries without inhibiting. | Pass |
| Data consistency | Each entity has one owner. `deadline` exists as Instant in DM-02 and unix ms on the wire (DM-10); the conversion happens once in RequestPlaneClient. Single-host assumption A-06 makes this safe. | Pass with assumption |
| Workflow completeness | All seven required sequences (normal, streaming, cancellation, worker failure, timeout, registration, shutdown) plus KV-aware and disaggregated flows exist; every step's interface matches its endpoints (automated). | Pass |
| Component dependencies | No dependency cycle between crates: md-protocol, md-config, md-metrics are leaves; md-frontend and md-worker depend only on leaves. The in-frontend cycle Registry <-> RequestManager is broken by an event channel (IF-032). | Pass |
| Security | Honest threat model: public port validated and optionally key-protected; internal planes are loopback and unauthenticated. Multi-node (EXT-04) must add auth/TLS first. | Pass (documented risk) |
| Failure handling | 13 failure modes analyzed; every one has detection and recovery or an explicit "request fails". The frontend is a single point of failure and is labeled so. Frozen workers hold requests until deadline (LIM-T05). | Pass with limitations |
| Scope feasibility | 12 milestones; each adds one main concept. At 7-8 h/day, M0-M8 is a realistic first block; M9 needs the GPU box; M10-M11 are the differentiators. Biggest schedule risks: vLLM KV-event hash alignment (OQ-04) and mock calibration (EXP-03). | Feasible |

## 3. Known risks

| Risk | Mitigation |
|---|---|
| vLLM API and KV-event format change between versions | Pin vLLM (OQ-03); IF-014/IF-022 marked `evolving`; GPU tests catch drift. |
| Mock engine results mistaken for real performance | Every report states engine mode; EXP-03 calibration before any mock-based claim. |
| Connection-per-request overhead dominates small requests | Measured in EXP-02; EXT-10 ready (versioned frames). |
| Scope creep toward full Dynamo | Classification table in [01](01-nvidia-dynamo-analysis.md#5-dynamo-vs-mini-dynamo); anything "later"/"out" needs an ADR to enter. |

## 4. Final acceptance criteria (from the blueprint)

| # | Criterion | Where it is satisfied |
|---|---|---|
| 1 | Explain what Mini Dynamo does | [00](00-project-definition.md) |
| 2 | Which Dynamo concepts it implements | [01 section 5](01-nvidia-dynamo-analysis.md#5-dynamo-vs-mini-dynamo) |
| 3-5 | Every FR, NFR, business rule | [02](02-srs.md) |
| 6 | Limitations and future extensions | [09](09-limitations-and-future-scope.md) |
| 7-8 | Every component and its responsibility | [04](04-component-catalog.md) |
| 9-10 | Every interface, exact source and destination | [05](05-interface-catalog.md) |
| 11 | Request lifecycle | [03 section 6](03-architecture.md#6-request-lifecycle) |
| 12 | Worker lifecycle | [06 SM-WORKER](06-data-models.md#state-machines), WF-06, WF-07 |
| 13 | GPU ownership and inference execution | [03 section 8](03-architecture.md#8-gpu-architecture-provisional), ADR-002 |
| 14 | KV ownership and transfer | RULE-008, RULE-013, [03 section 7](03-architecture.md#7-prefill-and-decode-architecture) |
| 15-17 | Trace requirement -> implementation, component -> interfaces, interface -> tests | [07](07-traceability-matrix.md) |
| 18 | Explore interactively | [`src/index.html`](../src/index.html), [architecture-explorer](architecture-explorer/README.md) |
| 19 | Which components first | [10](10-implementation-roadmap.md) |
| 20 | Change without losing track of impact | `tools/impact.py`, explorer highlighting, generated docs check |

## 5. Items that need your decision before M1

1. Approve the freeze checklist in [10](10-implementation-roadmap.md#architecture-freeze-checklist) (scope, foundational interfaces, state machines, error vocabulary).
2. Answer OQ-01 (hardware) when you reach M9; nothing before M9 depends on it.
