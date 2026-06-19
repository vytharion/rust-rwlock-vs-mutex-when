# rust-rwlock-vs-mutex-when

Companion repository for the article at https://rust.nicedx.com/rust-rwlock-vs-mutex-when/.

A short tour through five worked examples that pin down when `RwLock` actually
beats `Mutex` in production Rust code. We walk the read/write ratio threshold,
the deadlock pitfalls each primitive ships with, and how the `tokio::sync`
variants change the calculus once `.await` enters the picture.

## What this project demonstrates

1. **Lesson 1** — A baseline shared counter behind `std::sync::Mutex`, with multi-threaded increments and contention-aware timing.
2. **Lesson 2** — A read-heavy configuration cache behind `std::sync::RwLock`, with many concurrent readers and an occasional writer.
3. **Lesson 3** — A microbenchmark that sweeps the read/write ratio from 50/50 to 99/1 and prints the throughput crossover point where `RwLock` pulls ahead.
4. **Lesson 4** — The `tokio::sync` cousins (`Mutex`, `RwLock`), why their guards are `Send`, and when the async overhead is worth it.
5. **Lesson 5** — A deliberately-broken nested-lock example that deadlocks under load, plus the scope-based fix that pushes the guard's drop point earlier.

## Tech stack

- Rust 1.79+ (`edition = "2021"`)
- `tokio` 1.40 (`rt-multi-thread`, `sync`, `macros`, `time`)
- `parking_lot` 0.12 (a faster `Mutex` for one comparison)
- Cargo's built-in test runner (no external test framework)

## Prerequisites

- A Rust toolchain installed via [rustup](https://rustup.rs/) — `rustc 1.79` or newer
- Roughly 200 MB of disk for the `target/` build cache
- No system-level dependencies, no Docker, no native libraries

## Quick start

```bash
git clone https://github.com/vytharion/rust-rwlock-vs-mutex-when
cd rust-rwlock-vs-mutex-when
cargo build --release
cargo test --release
```

You should see `2 passed; 0 failed` from the scaffold test. Then run any of
the binaries that land in later commits:

```bash
cargo run --release --bin mutex_counter
cargo run --release --bin rwlock_config
cargo run --release --bin ratio_bench
cargo run --release --bin tokio_variants
cargo run --release --bin deadlock_demo
```

## Commit walkthrough

Step through the lessons chronologically. Each commit leaves the tree in a
runnable state — `cargo test --release` works at every commit.

(Populated after Phase 2 commits land.)

## Repo layout

```
src/
  lib.rs           — shared timing helper (Workload + WorkloadResult)
  bin/
    mutex_counter.rs   — Lesson 1
    rwlock_config.rs   — Lesson 2
    ratio_bench.rs     — Lesson 3
    tokio_variants.rs  — Lesson 4
    deadlock_demo.rs   — Lesson 5
tests/
  scaffold.rs      — sanity test that the workspace builds + lib helpers work
```

## License

MIT.
