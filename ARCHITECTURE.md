# Architecture

This document is a high-level map of `moth`: its core invariants, data flow, and subsystem boundaries. For deep dives into specific algorithms or wire formats, see `docs/design/`.

## Core Invariants

These rules are non-negotiable across the codebase:

1. **No centipawns in core.** Evaluation is natively probabilistic: `WDL` (Win/Draw/Loss), `Uncertainty`, and `MLH` (Moves Left Head).
2. **Zero hot-path allocations.** No `Box`, `Vec`, or `String` allocations inside board, CPU eval, or search loops.
3. **Lock-free search graph.** No `Mutex` or blocking locks on graph nodes. Concurrency relies on cache-line aligned atomics (`#[repr(C, align(64))]`) and lock-free ring buffers.
4. **Binary IPC first.** The core engine speaks a zero-copy binary streaming protocol. Legacy UCI is isolated in an external bridge binary.
5. **Reproducibility.** A deterministic mode (fixed node budget, deterministic batch reduction) must always be supported for regression testing.

## Non-Goals

- Supporting legacy UCI directly inside the engine core.
- Optimizing for 32-bit platforms or hardware without SIMD.
- Maintaining backward compatibility with old binary protocol versions prior to `v1.0`.

## System Data Flow

```text
                       ┌───────────────────────────────┐
                       │    Native Binary IPC (Shm)    │
                       └───────────────┬───────────────┘
                                       │ Streamed DAG deltas, WDL, telemetry
                                       ▼
┌──────────────────────────────────────────────────────────────────────────┐
│                           Search Core (Arena DAG)                        │
│  • Lock-free slab (u32 indices)         • Gumbel Sequential Halving root │
│  • SPTT (dynamic PVS ↔ PUCT switching)  • Certainty Propagation          │
│  • Adaptive utility: Objective ↔ Practical (HumanPolicy + TrapScore)     │
└───────────────┬──────────────────────────────────────────┬───────────────┘
                │ Tactical leaf checks                     │ Lock-free ring buffer
                │ (nanoseconds)                            │ (speculative batches)
                ▼                                          ▼
┌───────────────────────────────┐        ┌─────────────────────────────────┐
│     CPU Eval (SIMD NNUE)      │        │    GPU Eval (Transformer/QAT)   │
│  • Quantized int8/int16       │        │  • WDL + Uncertainty + MLH      │
│  • Finny Tables (king buckets)│        │  • EnginePolicy + HumanPolicy   │
│  • Online Correction History  │        │  • FortressHead                 │
└───────────────────────────────┘        └─────────────────────────────────┘

```

## Subsystems & Status

* **Board & Move Generation `[Planned]`**
`no_std`-compatible bitboards (`u64`), magic/PEXT move generation, Zobrist hashing, and `perft` verification.
* **Arena DAG & Hybrid Search `[Planned]`**
Pre-allocated memory slab (`mmap`) using `u32` node/edge indices to halve pointer overhead. Combines fast CPU PVS/Quiescence for forced tactics with PUCT over the DAG for strategic positions. Handles thread collisions via shared batch waiting rather than blind virtual loss.
* **Heterogeneous Evaluation `[Planned]`**
* *CPU layer:* incremental SIMD NNUE with Finny Tables and in-game Correction History.
* *GPU layer:* asynchronous speculative batcher that pre-fetches likely child nodes while the GPU computes the current batch.


* **Protocol & Observability `[Planned]`**
Zero-copy binary frames over Unix sockets or shared memory. Streams multi-branch DAG deltas, complexity metrics, and structured pipeline telemetry (GPU utilization, batch latency, NPS, cache hit rates).
* **Arena & Validation `[Planned]`**
Built-in match runner, SPRT validator, and evolutionary parameter tuner for search heuristics.

## Detailed Design Docs

* `docs/design/dag-memory.md` — Slab layout, `DagNode` bit-packing, and memory ordering.
* `docs/design/eval-pipeline.md` — CPU/GPU ring buffers, speculative batching, and network heads.
* `docs/design/search.md` — SPTT thresholds, Gumbel root, Search-Contempt, and `TrapScore` math.
* `docs/design/protocol.md` — Binary wire format and telemetry schema.
