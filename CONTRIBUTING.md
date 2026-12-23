# Contributing

Thanks for checking out `moth`. The project is still in early development, so please open an issue or discussion before working on large changes.

For small ideas, open a Proposal issue. For major architectural or protocol changes, submit an RFC using `docs/rfcs/0000-template.md` before writing code.

## Before Opening a PR

Run formatting, lints, and tests locally:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

```

## Guidelines

* **Keep PRs focused.** One change per pull request.
* **No regressions.** Non-functional changes must keep deterministic tests (`perft` and fixed-node searches) identical.
* **Prove strength gains.** Functional changes to search or evaluation should include SPRT results against `main` (and NPS / latency numbers for performance patches).
* **Minimal dependencies.** Avoid adding new crates unless necessary; disable default features where possible.
* **AI-assisted code.** Allowed if you understand, review, and test every line you submit. Unverified boilerplate PRs will be closed.

## License

By contributing, you agree that your contributions will be licensed under the [Blue Oak Model License 1.0.0](LICENSE.md).
