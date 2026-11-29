# Mini Dynamo

An educational, experimental distributed LLM inference system in Rust (and a little Python), inspired by [NVIDIA Dynamo](https://github.com/ai-dynamo/dynamo).

Mini Dynamo rebuilds Dynamo's core ideas at a size you can read end to end: a tokenizing HTTP frontend, worker registration with heartbeat leases, round-robin / least-loaded / **KV-cache-aware routing**, a request lifecycle with cancellation, deadlines, backpressure and migration, and **prefill/decode disaggregation** with KV transfer. Inference runs on a deterministic mock engine (CPU, for experiments and tests) or on vLLM (GPU) behind the same interface.

> **Status:** architecture blueprint frozen for review (milestone M0). No runtime code yet. Implementation proceeds milestone by milestone, see the [roadmap](docs/10-implementation-roadmap.md).

## Architecture at a glance

```mermaid
flowchart LR
  client([Client / md-bench]) -->|IF-001 HTTP + SSE| fe
  subgraph fe[md-frontend]
    gw[Gateway] --> rm[RequestManager] --> rt[Router]
    rt --> reg[WorkerRegistry]
    rt --> kvi[KvIndexer]
    rm --> pc[RequestPlaneClient]
    cs[ControlServer] --> reg
    cs --> kvi
  end
  pc -->|IF-010 TCP frames| w1
  subgraph w1[md-worker x N]
    ws[WorkerServer] --> adm[AdmissionScheduler] --> eng[Engine trait]
    eng --> mock[MockEngine]
    agent[WorkerAgent]
  end
  agent -->|IF-016/019 register, heartbeat, KV events| cs
  eng -->|IF-013 loopback| vllm[md-engine-vllm<br/>vLLM on GPU i]
```

## Explore the architecture

- **Interactive explorer:** open [`src/index.html`](src/index.html) in a browser (self-contained, no server needed). Layers, components, interfaces, requirements, data models, workflow playback, ADRs and docs, all generated from one data model. Click anything to highlight what it connects to.
- **Documents:**

| Doc | Contents |
|---|---|
| [00 Project definition](docs/00-project-definition.md) | Vision, scope, non-goals, assumptions, hardware questions |
| [01 NVIDIA Dynamo analysis](docs/01-nvidia-dynamo-analysis.md) | Source-level study of Dynamo (commit `d48216c`), workflows A-F, Dynamo vs Mini Dynamo |
| [02 SRS](docs/02-srs.md) | 7 business, 52 functional, 24 non-functional requirements, 16 business rules |
| [03 Architecture](docs/03-architecture.md) | Context, containers, components, processes, 9 sequence diagrams, P/D, GPU, deployment, observability |
| [04 Component catalog](docs/04-component-catalog.md) | 21 components with interfaces, data, errors, tests |
| [05 Interface catalog](docs/05-interface-catalog.md) | 35 interfaces with full contracts, dependency graph, versioning rules |
| [06 Data models](docs/06-data-models.md) | 20 entities, 4 state machines |
| [07 Traceability](docs/07-traceability-matrix.md) | BR -> FR -> component -> interface -> data -> test, plus gap analysis |
| [08 ADRs](docs/08-architecture-decisions/README.md) | Architecture style, backend, communication, discovery, tokenization |
| [09 Limitations, failures, future](docs/09-limitations-and-future-scope.md) | Honest simplifications, failure analysis, extension plan |
| [10 Roadmap](docs/10-implementation-roadmap.md) | Milestones M0-M12, freeze checklist, change-impact process |
| [11 Validation](docs/11-validation-report.md) | Automated and manual consistency checks |

## Single source of truth

Everything architectural lives in [`docs/architecture-explorer/data/*.json`](docs/architecture-explorer/data). Catalogs, matrices, diagrams, ADRs and the explorer are generated from it:

```bash
python3 tools/generate_docs.py           # regenerate docs and diagrams
python3 -m pytest tests/architecture     # schema, references, traceability, staleness
python3 tools/impact.py IF-010           # what is affected if this interface changes?
cd docs/architecture-explorer && npm run build   # rebuild src/index.html
```

## Repository layout

```text
docs/                         blueprint (see table above)
docs/architecture-explorer/   explorer source + the architecture data model
docs/diagrams/                generated Mermaid diagrams
schemas/                      JSON Schemas: wire request, worker registration, interface records
tests/architecture/           consistency tests for the blueprint
tools/                        doc generator and impact analysis
src/index.html                built, self-contained architecture explorer
```

Planned code layout (from M0): `crates/md-protocol`, `md-config`, `md-metrics`, `md-frontend`, `md-worker`, `md-bench`, and `python/md_engine_vllm`.

## Relationship to NVIDIA Dynamo

Mini Dynamo is an independent learning project, not affiliated with NVIDIA. It reimplements ideas, not code. Where it simplifies Dynamo, [09](docs/09-limitations-and-future-scope.md) says so.

## License

Apache-2.0 is intended (to match the ecosystem it learns from). Add the `LICENSE` file from GitHub's license picker before the first code milestone.
