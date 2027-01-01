default:
    @just --list

check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
    cargo nextest run --workspace --all-features
    cargo test --workspace --doc --all-features

cov:
    cargo llvm-cov --workspace --all-features --summary-only

ci-extra:
    cargo deny check
    cargo shear

fmt:
    cargo fmt --all

doc:
    cargo doc --workspace --no-deps --all-features --open