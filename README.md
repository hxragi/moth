# `moth`

An experimental chess engine written in Rust.

> **Status:** Early development. Internals, binary protocol, and architecture are actively changing.

## Goals

- **No centipawns in core.** Evaluation is represented natively as `WDL`, uncertainty, and expected moves left (`MLH`).
- **DAG search in arena memory.** Lock-free directed acyclic graph with `u32` node indices and zero hot-path allocations.
- **Heterogeneous CPU + GPU pipeline.** Fast quantized SIMD NNUE on CPU for tactical verification paired with asynchronous GPU batching for strategic evaluation and human-move modeling.
- **Native binary IPC.** Zero-copy streaming protocol instead of parsing text. Legacy UCI support lives in a separate bridge.

## Building

Requires a Rust toolchain with Edition 2024 support.

```sh
RUSTFLAGS="-C target-cpu=native" cargo build --release

```

Run tests:

```sh
cargo test --workspace

```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Licensed under the [Blue Oak Model License 1.0.0](LICENSE.md).
