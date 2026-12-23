# RFC 0001: Atomic Workspace Crate Layout

- **Status:** Draft
- **Author:** @hxragi
- **Tracking Issue:** #

## Summary

Organize `moth` as a layered workspace of single-responsibility crates so that `unsafe` code, heavy ML dependencies, and `no_std` core logic stay strictly isolated while supporting fast parallel builds. Crates are created incrementally phase-by-phase rather than all at once.

## Motivation

`moth` combines low-level `no_std` board logic, lock-free arena memory management, SIMD NNUE inference, asynchronous GPU batching, hybrid search, and a binary IPC protocol. Without strict crate boundaries:

- `unsafe` blocks risk leaking across unrelated modules, weakening the workspace-level `unsafe_code = "forbid"` lint.
- Heavy ML dependencies can slow down compilation and testing of pure search and board code.
- Changes in one subsystem trigger unnecessary recompilation across the entire engine.

## Design

### Naming Convention

- `moth-slab` is used for the low-level memory arena allocator to avoid colliding with `bins/moth-arena`.
- All library crates live under `crates/` and all executable binaries under `bins/`.

### Layer 0 — Primitives (`no_std`, no internal dependencies)

| Crate | Single Responsibility |
| --- | --- |
| `moth-types` | Core chess value types: `Color`, `Piece`, `PieceType`, `Square`, `CastlingRights`, `Move` (`u16`). |
| `moth-bitboard` | `Bitboard(u64)`, bitwise operations, masks, and bit iterators. |
| `moth-zobrist` | 64-bit Zobrist hash tables and keys (position, pawn, minor, major). |
| `moth-eval-types` | Native probabilistic eval types: `Wdl`, `Uncertainty`, `Mlh`, `EvalPrior` (fixed-point packing), `ProvenState`. |
| `moth-ids` | Typed arena indices: `NodeId(u32)`, `EdgeId(u32)` (`NONE` sentinel and conversions). |

### Layer 1 — Chess Core (`no_std`, zero hot-path allocations)

| Crate | Single Responsibility |
| --- | --- |
| `moth-movegen` | Pseudo-legal and legal move generation (magic/PEXT tables, attack rays, check detection). |
| `moth-board` | `Position` state, `make_move`/`unmake_move`, legality, and terminal detection (mate, stalemate, 50-move, repetition). |
| `moth-fen` | FEN and LAN parsing/formatting (boundary-only: tests, `moth-uci`, `moth-arena`). |

`perft` verification lives as integration tests inside `moth-board` (with deep `perft(6+)` marked `#[ignore]`), avoiding an extra crate.

### Layer 2 — Memory & Concurrency

| Crate | Single Responsibility |
| --- | --- |
| `moth-slab` | Pre-allocated slab allocator over `memmap2` / bump cursor (`AtomicU32`). |
| `moth-ring` | Lock-free MPSC/SPSC ring buffers (for CPU ↔ GPU batching and IPC). |
| `moth-dag` | `DagNode` (64B), `DagEdge` (16B), CAS expansion, `w_sum`/`d_sum` backpropagation, epoch reuse. |
| `moth-tt` | Open-addressed lock-free transposition index (`zobrist -> NodeId`). |

### Layer 3 — Evaluation Pipeline

| Crate | Single Responsibility |
| --- | --- |
| `moth-eval-traits` | `CpuEvaluator` and `GpuEvaluator` traits (decouples search and tests from concrete backends). |
| `moth-simd` | Thin SIMD primitives with runtime/compile-time dispatch (`AVX-512`, `AVX2`, `NEON`). |
| `moth-nnue` | Quantized SIMD NNUE (`int8`/`int16`, 3-logit `WDL` head). |
| `moth-finny` | Thread-local Finny Tables indexed by `(side, king_bucket)`. |
| `moth-corr-hist` | Lock-free online Correction History EMA tables (pawn/minor/major). |
| `moth-eval-cpu` | CPU facade composing `moth-nnue`, `moth-finny`, and `moth-corr-hist` behind `CpuEvaluator`. |
| `moth-gpu-encoder` | Encodes `Position` into `64 × C` tensor (piece planes + explicit threat planes). |
| `moth-gpu-batcher` | Async speculative batcher over `moth-ring` (`max_batch_size`, `max_wait_us`, shared collisions). |
| `moth-gpu-backend` | Inference backend implementations (`ort` / `candle` / `burn` behind feature flags). |
| `moth-eval-gpu` | GPU facade composing `moth-gpu-encoder`, `moth-gpu-batcher`, and `moth-gpu-backend` behind `GpuEvaluator`. |

### Layer 4 — Hybrid Search & Decision

| Crate | Single Responsibility |
| --- | --- |
| `moth-search-params` | Search hyperparameters (`c_puct`, `contempt`, `alpha`, `gamma`, SPTT thresholds). |
| `moth-pvs` | Tactical CPU search: bounded PVS, alpha-beta, LMR, quiescence. |
| `moth-puct` | Strategic DAG search: PUCT with `Uncertainty`, `Search-Contempt`, `MLH`, and Certainty Propagation. |
| `moth-gumbel` | Root Gumbel Sequential Halving (low-budget and deterministic modes). |
| `moth-utility` | Final move selection: objective vs. practical utility, `TrapScore(m)`, objective guardrail. |
| `moth-search` | Orchestrator: SPTT routing (`moth-pvs` ↔ `moth-puct`), worker pool, deterministic barriers, delta streaming. |

### Layer 5 — Protocol & Observability

| Crate | Single Responsibility |
| --- | --- |
| `moth-proto-wire` | Zero-copy binary format (`FrameHeader`, `MessageType`, `no_std` codec). |
| `moth-telemetry` | `TelemetryFrame` schema and lock-free metric counters/aggregators. |
| `moth-ipc-unix` | Unix Domain Socket transport. |
| `moth-ipc-shm` | Shared-memory ring-buffer transport over `moth-ring`. |

### Binaries (`bins/`)

| Binary | Responsibility |
| --- | --- |
| `moth` | Main engine binary (`moth-search` + `moth-eval-*` + `moth-ipc-*`). |
| `moth-uci` | Isolated UCI ↔ `moth-proto-wire` bridge (`moth-fen`, `moth-board`). |
| `moth-arena` | Match runner and SPRT validator. |
| `moth-tuner` | Evolutionary parameter tuner (`moth-search-params` + `moth-arena`). |

### Incremental Creation Plan

To avoid boilerplate churn while APIs are still unstable, crates are created layer-by-layer rather than all at once:

1. **Phase 1:** Layer 0 (`moth-types`, `moth-bitboard`, `moth-zobrist`, `moth-eval-types`, `moth-ids`) and Layer 1 (`moth-movegen`, `moth-board`, `moth-fen`).
2. **Phase 2:** Layer 2 (`moth-slab`, `moth-ring`, `moth-dag`, `moth-tt`).
3. **Phase 3:** Layer 3 (`moth-eval-traits` + CPU evaluation, then GPU evaluation behind feature flags).
4. **Phase 4:** Layer 4 (`moth-search-params`, `moth-pvs`, `moth-puct`, `moth-gumbel`, `moth-utility`, `moth-search`).
5. **Phase 5:** Layer 5 and `bins/`.

## Invariants & Constraints

- **Hot-path allocations:** Layer 0, Layer 1, `moth-dag`, `moth-nnue`, `moth-pvs`, and `moth-puct` must not allocate on the hot path.
- **`unsafe` isolation:** Workspace `unsafe_code = "forbid"` stays enabled globally. Only `moth-slab`, `moth-simd`, and `moth-ipc-shm` may opt in locally via explicit, documented overrides.
- **No dependency cycles:** Lower layers never depend on higher layers.
- **Determinism:** Fixed-node deterministic mode is preserved through canonical reduction order in `moth-dag` and `moth-gumbel`.

## Drawbacks

- **Higher boilerplate early on:** More `Cargo.toml` manifests, explicit re-exports, and cross-crate visibility rules than a monolith or a 7-crate layout.
- **Boundary churn while APIs are unstable:** Splitting types into separate crates before the first working engine increases the cost of moving a type or changing a signature across layers.
- **Cognitive overhead for contributors:** Navigating ~30 small crates requires clear layer documentation (this RFC).

## Alternatives Considered

- **Single monolithic crate:** Rejected because it prevents isolating `unsafe`, leaks heavy GPU dependencies into tests, and slows down incremental rebuilds.
- **Coarse 7-crate layout (`core`, `board`, `dag`, `eval-cpu`, `eval-gpu`, `search`, `protocol`):** Simpler initially, but bundles unrelated concerns and weakens single-responsibility boundaries.

## Prior Art

- **`tokio` / `solana`:** Split low-level primitives, codecs, transports, and heavy integrations into small, focused crates with minimal dependencies to keep compile times fast and `unsafe` auditable.
- **Traditional chess engines:** Usually ship as a single crate or binary, which works for pure CPU alpha-beta engines but becomes harder to maintain once SIMD NNUE, async GPU batching, a custom binary IPC protocol, and an external UCI bridge coexist.

## Unresolved Questions

None. All initial questions were resolved.

## Validation Plan

- `cargo check --workspace` and `cargo test --workspace` pass cleanly without ML feature flags enabled.
- `cargo clippy --workspace --all-targets` enforces `unsafe_code = "forbid"` everywhere except the three allowed leaf crates.
- Dependency graph contains zero cycles and respects strict layer ordering.
