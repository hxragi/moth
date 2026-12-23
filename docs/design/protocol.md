# Native Binary Protocol & Telemetry (`moth`)

> **Status:** `[Planned]`

## 1. Overview

`moth` does not parse text commands in the core engine. All external communication uses a **zero-copy, little-endian binary streaming protocol** over either:
- **Unix Domain Sockets** (default for CLI, TUI, and local GUIs), or
- **Shared-Memory Ring Buffer** (ultra-low-latency mode for `arena` and high-frequency analysis).

Legacy UCI compatibility is handled exclusively by a separate `uci-bridge` binary that translates UCI text lines to/from this protocol.

## 2. Frame Layout

Every message consists of a fixed 16-byte aligned header followed by a flat payload:

```rust
#[repr(C)]
pub struct FrameHeader {
    /// Magic bytes: b"MOTH" (0x48544F4D)
    pub magic: u32,
    /// Protocol version (currently 1)
    pub version: u16,
    /// Message discriminant (see MessageType)
    pub msg_type: u16,
    /// Payload length in bytes (must be 8-byte aligned)
    pub payload_len: u32,
    /// Monotonic sequence number for ordering and drop detection
    pub seq_id: u32,
}
```

## 3. Message Types

### Client → Engine (Commands)

| `msg_type` | Name | Payload |
| --- | --- | --- |
| `0x0001` | `SetPosition` | Packed board state (bitboards + metadata) + move history (`u16[]`) |
| `0x0002` | `Go` | Budget limits (`max_nodes`, `max_time_ms`, `deterministic`), `alpha` (practicality), `contempt`, `target_human_elo` |
| `0x0003` | `Stop` | Empty (triggers immediate graceful halt and `BestMove` emission) |
| `0x0004` | `Configure` | Arena memory size (MB), CPU threads, GPU batch size, `max_wait_us`, model paths |

### Engine → Client (Streams)

| `msg_type` | Name | Payload |
| --- | --- | --- |
| `0x1001` | `SearchDelta` | Top-$K$ root branches: `(mv, visits, WDL, uncertainty, mlh, trap_score, pv_moves[])` |
| `0x1002` | `HumanInsight` | Top-3 predicted human replies (`mv`, `human_prob`, `refutation_wdl`, `refutation_pv[]`) |
| `0x1003` | `BestMove` | Final selected `mv`, ponder `mv`, final `WDL`, `mlh`, and `proven_state` |
| `0x1004` | `Telemetry` | Structured pipeline metrics (emitted periodically, e.g., every 100 ms) |
| `0x10FF` | `Error` | Numeric error code + UTF-8 diagnostic message |

## 4. Telemetry Schema (`0x1004`)

Designed for direct ingestion by TUI dashboards, `tracing`, and `arena` benchmarks:

```rust
#[repr(C)]
pub struct TelemetryFrame {
    pub elapsed_ms: u64,
    pub cpu_nodes: u64,
    pub gpu_evals: u64,
    pub cpu_nps: u64,
    pub gpu_nps: u64,
    pub gpu_batch_avg_size: f32,
    pub gpu_batch_latency_us: f32,
    pub gpu_utilization_pct: f32,
    pub dag_arena_used_pct: f32,
    pub dag_collision_rate: f32,
    pub finny_hit_rate: f32,
    pub corr_hist_abs_delta: f32,
    pub _pad: u32,
}
```

## 5. Error Handling & Strictness

* Malformed frames, invalid magic bytes, or illegal positions in `SetPosition` immediately emit an `Error` frame (`0x10FF`) without mutating engine state.
* The engine never silently ignores invalid commands or corrupt positions.
