check:
    #!/usr/bin/env bash
    set -euo pipefail
    if find bins crates -name 'Cargo.toml' -type f -print -quit | grep -q .; then
        cargo fmt --all -- --check
        cargo clippy --workspace --all-targets --all-features -- -D warnings
        RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
        cargo nextest run --workspace --all-features
        cargo test --workspace --doc --all-features
    else
        echo "No Rust packages yet; nothing to check."
    fi

cov:
    cargo llvm-cov --workspace --all-features --summary-only

ci-extra:
    #!/usr/bin/env bash
    set -euo pipefail
    if find bins crates -name 'Cargo.toml' -type f -print -quit | grep -q .; then
        cargo deny check
        cargo shear
        cargo semver-checks --workspace
    else
        echo "No Rust packages yet; nothing to check."
    fi
