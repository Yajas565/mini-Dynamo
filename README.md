# Mini Dynamo

A distributed LLM inference system in Rust (and a little Python), inspired by [NVIDIA Dynamo](https://github.com/ai-dynamo/dynamo).

Mini Dynamo rebuilds Dynamo's core ideas : a tokenizing HTTP frontend, worker registration with heartbeat leases, round-robin / least-loaded / **KV-cache-aware routing**, a request lifecycle with cancellation, deadlines, backpressure and migration, and **prefill/decode disaggregation** with KV transfer. 



