# Mini Dynamo

A distributed LLM inference system in Rust (and a little Python), inspired by [NVIDIA Dynamo](https://github.com/ai-dynamo/dynamo).

Mini Dynamo rebuilds Dynamo's core ideas : a tokenizing HTTP frontend, worker registration with heartbeat leases, round-robin / least-loaded / **KV-cache-aware routing**, a request lifecycle with cancellation, deadlines, backpressure and migration, and **prefill/decode disaggregation** with KV transfer. 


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

