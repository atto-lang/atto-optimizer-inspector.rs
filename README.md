# Explain recorded optimization decisions

Filter normalized optimization remarks by function and summarize the number of applied and missed decisions in source order.

## Input

Use `FUNCTION PASS applied|missed REASON...`, one remark per line. Pass a function name on the command line.

## Run

```sh
cargo run --locked -- render < examples/input.txt
```

Expected stdout:

```text
inline missed: callsite budget exceeded
loop-unroll applied: constant trip count
applied=1 missed=1
```

Run the tests with `cargo test --locked`.

## Current scope

The tool reads normalized remarks. Compiler instrumentation, LLVM remark-file adapters and live profiling are future work.

This project covers the scope proposed under `atto-explain.rs`.

## Input limits

Standard input is limited to 1 MiB.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang compiler optimization inspection CLI.

### Responsibilities

Inspect optimization decisions and semantic obligations.

### Command-line interface

Target launcher interface:

```bash
atto optimizer-inspect --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-optimizer-inspector.rs |
| Language | Rust |
| Category | compiler |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, compiler |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
