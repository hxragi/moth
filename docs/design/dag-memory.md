# DAG Memory Layout & Concurrency (`moth`)

> **Status:** `[Planned]`

## 1. Overview

`moth` replaces the traditional "Search Tree + Transposition Table" split with a single **Lock-Free Directed Acyclic Graph (DAG)** backed by a pre-allocated memory arena. Transpositions merge natively at the node level via a lock-free hash index, eliminating redundant subtrees and TT overwrite artifacts.

## 2. Arena Allocation (Slab Model)

At startup, the engine maps a single contiguous virtual memory region (`mmap` / `VirtualAlloc`) partitioned into three fixed-capacity arenas:

1. **Node Arena (`DagNode[]`):** Indexed by `NodeId(u32)`. Index `0` is reserved as `NodeId::NONE`.
2. **Edge Arena (`DagEdge[]`):** Indexed by `EdgeId(u32)`. Edges for a given node are allocated contiguously via a bump allocator (`AtomicU32` cursor).
3. **Transposition Index (`AtomicU64[]`):** Open-addressed lock-free hash table mapping `zobrist_hash` → `NodeId(u32)` to merge transpositions on node creation.

Using `u32` indices instead of 64-bit pointers halves edge memory overhead and maximizes L2/L3 cache density (supporting up to $2^{32} - 1$ nodes/edges).

## 3. Data Structures & Bit-Packing

### `DagNode` (64 bytes, 1 cache line)

Aligned to 64 bytes to completely eliminate false sharing between CPU worker threads.

```rust
#[repr(C, align(64))]
pub struct DagNode {
    /// Full 64-bit Zobrist hash of the position (including side-to-move, castling, ep).
    pub zobrist: u64,

    /// Bit-packed atomic metadata:
    /// - bits  0..32: visits (u32) — total completed visits across all paths
    /// - bits 32..48: in_flight (u16) — active workers / virtual loss counter
    /// - bits 48..52: proven_state (u4) — 0=Unknown, 1=ProvenWin, 2=ProvenDraw, 3=ProvenLoss
    /// - bits 52..54: node_kind (u2) — 0=Unclassified, 1=Tactical (CPU), 2=Strategic (GPU), 3=Terminal
    /// - bits 54..64: flags (u10) — expansion lock bit (bit 54), gpu_queued bit (bit 55), etc.
    pub meta: AtomicU64,

    /// Fixed-point accumulated Win probability (Q32.32: sum of W * 2^32).
    pub w_sum: AtomicU64,

    /// Fixed-point accumulated Draw probability (Q32.32: sum of D * 2^32).
    pub d_sum: AtomicU64,

    /// Packed static/prior evaluation (from CPU NNUE or GPU Transformer):
    /// - bits  0..16: prior_w (u16, scaled 0..=65535)
    /// - bits 16..32: prior_d (u16, scaled 0..=65535)
    /// - bits 32..48: uncertainty (u16, variance proxy 0..=65535)
    /// - bits 48..64: mlh (u16, expected plies remaining, Q8.8)
    pub eval_prior: AtomicU64,

    /// Index of the first outgoing edge in the Edge Arena (`0` if unexpanded).
    pub first_edge: AtomicU32,

    /// Number of legal outgoing edges.
    pub edge_count: AtomicU16,

    /// Search generation / epoch counter (used for lazy garbage collection / reuse).
    pub epoch: AtomicU16,

    /// Head of the collision wait-list or primary parent hint.
    pub wait_hint: AtomicU32,

    pub _pad: [u8; 12],
}
```

### `DagEdge` (16 bytes, 4 edges per cache line)

Because a `DagNode` can be reached via multiple transpositions, edge-specific visit counts are stored on the edge itself.

```rust
#[repr(C, align(16))]
pub struct DagEdge {
    /// Compact 16-bit move encoding (from: 6b, to: 6b, flags: 4b).
    pub mv: u16,

    /// Objective policy prior from EnginePolicy (quantized 0..=65535).
    pub engine_policy: u16,

    /// Human move probability from HumanPolicy (quantized 0..=65535).
    pub human_policy: u16,

    /// Edge flags (tactical, capture, check, proven-pruned).
    pub flags: u16,

    /// Target child node (`0` = unexpanded leaf).
    pub target: AtomicU32,

    /// Edge-specific traversal count.
    pub visits: AtomicU32,
}
```

## 4. Memory Ordering & Lock-Free Protocol

* **Node Expansion (CAS):** A worker claiming an unexpanded leaf sets the `EXPANSION_LOCK` bit (bit 54 of `meta`) via `compare_exchange(..., Acquire, Relaxed)`. On success, it allocates `edge_count` contiguous `DagEdge` entries, writes `first_edge` and `edge_count` with `Release`, and clears the lock bit.
* **Transposition Merging:** Before allocating a new `DagNode`, the worker probes the Transposition Index using `zobrist`. If found and `zobrist` matches, `edge.target` is linked to the existing `NodeId` via `store(Release)`.
* **Backpropagation:** `w_sum`, `d_sum`, and `meta.visits` are updated with `fetch_add(..., Relaxed)` (with `in_flight` decremented simultaneously in `meta`). Loss probability is derived implicitly as $L = 1.0 - W - D$.
* **Epoch Reuse:** On root advancement (new move played), `epoch` increments. Nodes from previous epochs not reachable from the new root are reclaimed lazily or reset when the arena reaches a high-water mark (e.g., 90% capacity).

## 5. Deterministic Mode

When `deterministic = true`:

* Worker threads operate on fixed-size deterministic batch windows.
* `DagNode` allocation and `w_sum`/`d_sum` reductions are committed in canonical `(worker_id, batch_slot)` order at synchronization barriers, guaranteeing bit-identical graphs and move selection across runs.
