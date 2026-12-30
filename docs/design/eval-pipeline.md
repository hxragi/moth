# Heterogeneous Evaluation Pipeline (`moth`)

> **Status:** `[Planned]`

## 1. Overview

`moth` splits evaluation into two asynchronous tiers so neither CPU nor GPU stalls waiting for the other:
- **CPU Tier (`eval-cpu`):** Nanosecond-scale tactical evaluation for forced lines, quiescence, and leaf sanity checks.
- **GPU Tier (`eval-gpu`):** Microsecond-scale batched strategic evaluation using a compact Transformer/MetaFormer with multi-head outputs.

## 2. CPU Tier: Quantized SIMD NNUE

### Architecture
- **Input:** King-bucketed HalfKA-style feature set (or compact piece-square + threat features), quantized to `int16` for the accumulator and `int8` for hidden layers.
- **Output:** Direct 3-logit `WDL` head (no centipawn conversion).
- **SIMD Targets:** Compile-time and runtime dispatch for `AVX-512`, `AVX2`, and `NEON`. Zero heap allocations; accumulators live on the search stack.

### Finny Tables (King-Bucket Cache)
When a king moves across bucket boundaries, rebuilding the NNUE accumulator from scratch is expensive. Each CPU worker maintains a thread-local **Finny Table** indexed by `(side, king_bucket)`:
- Stores the last cached `(Bitboard[12], Accumulator)` for that bucket.
- On bucket change, computes `added = current & !cached` and `removed = cached & !current`, applying only the sparse delta to the cached accumulator.

### Online Correction History
To fix systematic static evaluation errors (e.g., closed endgames, opposite-colored bishops) during a live game:
- Thread-shared lock-free tables indexed by `(side_to_move, pawn_hash)`, `(side_to_move, minor_hash)`, and `(side_to_move, major_hash)`.
- Whenever a deep search or GPU evaluation diverges from the static CPU NNUE `WDL`, the residual error is blended into the corresponding table entries using an exponential moving average.
- Applied as a logit bias before softmax on subsequent CPU evaluations.

## 3. GPU Tier: Multi-Head Transformer

### Input Representation
Compact per-square token tensor (`64 × C`), encoding:
- Piece planes (12), castling rights, en passant, 50-move rule counter.
- **Explicit threat/attack planes** (squares attacked/defended by each side) so attention layers focus on deep plans rather than re-learning basic piece geometry.
- Quantization-Aware Training (QAT) targeting `FP16` / `INT8` inference via ONNX Runtime (`ort`) or `candle`/`burn`.

### Output Heads
Every GPU inference returns 6 outputs per position:
1. **`WDL` (3 floats):** Objective `(Win, Draw, Loss)` probabilities.
2. **`Uncertainty` (1 float):** Predicted variance/instability of the position (drives PUCT exploration).
3. **`EnginePolicy` (legal moves):** Prior probability distribution of objectively strong moves.
4. **`HumanPolicy` (legal moves):** Predicted move distribution of a human player at target Elo $E_{\text{target}}$ (used for `TrapScore`).
5. **`MLH` (1 float):** Expected plies remaining until game termination.
6. **`FortressHead` (1 float):** Probability $p_{\text{fort}} \in [0, 1]$ that the position is a theoretical fortress. If $p_{\text{fort}} > \tau_{\text{fort}}$, `WDL` is damped toward `(0, 1, 0)`.

## 4. Asynchronous CPU ↔ GPU Ring Buffer & Speculative Batching

```text
CPU Workers ──[MPSC Lock-Free Ring]──▶ GPU Dispatcher ──▶ [GPU Inference]
     ▲                                                           │
     └────────────────[SPSC/Broadcast Result Ring]───────────────┘
```

### Batch Formation

The GPU Dispatcher collects requests from the MPSC ring buffer and fires a batch as soon as **either**:

* `batch.len() == max_batch_size` (e.g., 32–128, tuned per GPU), **or**
* `elapsed >= max_wait_us` (e.g., 50–150 µs) to prevent tail-latency stalls.

### Speculative Batching

While the GPU is actively executing Batch $N$:

* Instead of idling, a lightweight prefetch pass inspects the highest-`EnginePolicy` unexpanded children of the top nodes in Batch $N$ (or current frontier) and pre-encodes their input tensors into a staging buffer for Batch $N+1$.
* If search confirms those nodes, their tensors are already encoded and pinned in host memory, keeping GPU utilization near 95–100%.

### Shared Collisions

If Worker B traverses into a `DagNode` whose `GPU_QUEUED` flag (bit 55 of `meta`) is already set:

* Worker B does **not** enqueue a duplicate GPU request and does **not** apply excessive virtual loss that would force it into garbage lines.
* Instead, it registers a lightweight continuation (or yields to a secondary frontier branch) and shares the backpropagation result when the single in-flight batch completes.

## 5. CPU-Only Mode

When GPU inference (`eval-gpu`) is unavailable or explicitly disabled:
- Evaluation runs exclusively on `eval-cpu` (SIMD NNUE with Finny Tables and Correction History).
- Search stays in CPU PVS/Quiescence mode without GPU batching; no ring-buffer dispatcher is spawned.
- GPU-only outputs (`HumanPolicy`, `FortressHead`, `TrapScore`) are disabled and reported as unavailable in the protocol.
- `Uncertainty` and `MLH` fall back to search-derived proxies or remain unset until a GPU or external model is configured.
