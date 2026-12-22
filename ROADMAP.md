# Rust learning roadmap

Goal: get from Rust basics to writing Kubernetes tools and controllers with kube-rs and Tokio.

Last updated: 2026-12-22

## How we work

For each topic:

1. **Explain**: short explanation with a small runnable example.
2. **Exercise**: a file with `todo!()` stubs and tests; make `cargo test` pass.
3. **Review**: Claude reviews the solution and explains compiler errors.
4. **Mini-project**: each stage ends with a small build.

The learner writes the code. Claude explains, sets exercises, and reviews.

## Repo layout

The root is a Cargo workspace. Each stage is its own folder and package, added to
`members` in the root `Cargo.toml` when we reach it.

| Folder | Package | Status |
|---|---|---|
| `01-basics/` | `basics` | in progress |
| `02-ecosystem/` | not created yet | |
| `03-async-tokio/` | not created yet | |
| `04-kube/` | not created yet | |

Commands name the package: `cargo test -p basics warmup`, `cargo run -p basics`.

## Current position

**Next step: choose and build the stage 1 mini-project** (a small CLI tool), then stage 2.

Enums, `match`, and `Option` finished 2026-12-09. `Result` and `?` finished 2026-12-10. Collections finished 2026-12-14. Traits and generics finished 2026-12-17. Lifetimes finished 2026-12-18. Closures and iterators finished 2026-12-20. Trait objects and errors finished 2026-12-20. Combinators and patterns finished 2026-12-20. Threads finished 2026-12-20 (with AI help, see the help log). Concurrency patterns finished 2026-12-22 (with AI help, see the help log).

Warm-up finished 2026-12-09: ownership and borrowing are solid, no extra review needed.

## Help log

Lessons where the learner needed AI help to understand the concept or to write the answers.
Redo these from scratch (delete the answers, keep the tests) before relying on them.

| Date | Lesson | Help needed with | Redo before |
|---|---|---|---|
| 2026-12-20 | Threads (`threads.rs`) | understanding the concepts (`spawn`/`join`, `move`, scoped threads) and writing the answers. Same day: answered all 4 concept questions correctly (`move`, lazy iterators, cloning for a thread, `Rc` vs `Arc`), so the concepts are understood; the code still needs a solo redo | Stage 3 (async and Tokio) |
| 2026-12-22 | Concurrency patterns (`concurrency.rs`) | understanding the concepts, and writing the code for a few exercises. Reviewed: fixed a boundary bug in `stats` (`> 5` instead of `>= 5`). Explained correctly why `let next = rx.lock().unwrap().recv();` drops the `MutexGuard` at the end of the statement while `while let` holds it for the loop body. The code still needs a solo redo | Stage 3 (async and Tokio) |

## Stage 1: Core Rust (`01-basics/`)

- [x] Ownership, borrowing, slices (`borrow_rules.rs`)
- [x] Structs (`structs.rs`)
- [x] Methods (`methods.rs`)
- [x] Warm-up review (`warmup.rs`)
- [x] Enums, `match`, and `Option` (`enums.rs`)
- [x] `Result` and the `?` operator (`results.rs`)
- [x] Collections: `Vec`, `String`, `HashMap` (`collections.rs`)
- [x] Traits (`traits.rs`)
- [x] Generics (`generics.rs`)
- [x] Lifetimes (`lifetimes.rs`)
- [x] Closures and iterators (`iterators.rs`)
- [x] Trait objects (`dyn`, `Box`), `From`/`Into`, the `Error` trait (`trait_objects.rs`)
- [x] Combinators (`map_err`, `and_then`, `ok_or_else`) and patterns (`let`-`else`, `while let`, match guards, `matches!`) (`combinators.rs`)
- [x] Threads (`threads.rs`): `thread::spawn`, `move` closures, `join`, scoped threads, `Send` and `Sync`, done with AI help
- [x] Concurrency patterns (`concurrency.rs`): `Arc`, `Mutex`, `RwLock`, atomics, `mpsc` channels, worker pools, avoiding deadlocks, done with AI help
- [ ] Mini-project: small CLI tool (to be chosen)

## Stage 2: Ecosystem (`02-ecosystem/`)

- [ ] Modules, crates, adding dependencies
- [ ] `serde` with JSON and YAML
- [ ] Error handling with `thiserror` and `anyhow`
- [ ] Mini-project: CLI that parses and validates a YAML file

## Stage 3: Async and Tokio (`03-async-tokio/`)

- [ ] Threads vs async: when each one fits
- [ ] `async`/`await` and futures
- [ ] `tokio::spawn` and tasks
- [ ] `select!`, timeouts
- [ ] Channels (`mpsc`, `oneshot`): the async versions of the std channels from stage 1
- [ ] Shared state: `Arc<Mutex<T>>` in async code, `std::sync::Mutex` vs `tokio::sync::Mutex`
- [ ] Streams
- [ ] Mini-project: concurrent fetcher

## Stage 4: kube-rs (`04-kube/`)

Needs a local cluster: `kind`, `minikube`, or Docker Desktop's Kubernetes.

- [ ] `Client` and `Api<T>`: list and get pods
- [ ] Create, patch, delete
- [ ] Watchers
- [ ] Custom resource definition (CRD) with `CustomResource` derive
- [ ] Controller with `kube::runtime`
- [ ] Final project: a small operator

## Resources

- The Rust Book and Rustlings (core language)
- Official Tokio tutorial (async)
- kube.rs docs and the kube-rs `examples/` folder (Kubernetes)
