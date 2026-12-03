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
