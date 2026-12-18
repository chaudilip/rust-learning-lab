# Rust learning roadmap

Goal: get from Rust basics to writing Kubernetes tools and controllers with kube-rs and Tokio.

Last updated: 2026-12-18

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

**Next step: closures and iterators in `01-basics/src/iterators.rs`** (`cargo test -p basics iterators`).

After that: the stage 1 mini-project (a small CLI tool, still to be chosen), then stage 2.

Enums, `match`, and `Option` finished 2026-12-09. `Result` and `?` finished 2026-12-10. Collections finished 2026-12-14. Traits and generics finished 2026-12-17. Lifetimes finished 2026-12-18.

Warm-up finished 2026-12-09: ownership and borrowing are solid, no extra review needed.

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
- [ ] Closures and iterators (`iterators.rs`), exercise set, in progress
- [ ] Mini-project: small CLI tool (to be chosen)

## Stage 2: Ecosystem (`02-ecosystem/`)

- [ ] Modules, crates, adding dependencies
- [ ] `serde` with JSON and YAML
- [ ] Error handling with `thiserror` and `anyhow`
- [ ] Mini-project: CLI that parses and validates a YAML file

## Stage 3: Async and Tokio (`03-async-tokio/`)

- [ ] `async`/`await` and futures
- [ ] `tokio::spawn` and tasks
- [ ] `select!`, timeouts
- [ ] Channels (`mpsc`, `oneshot`)
- [ ] Shared state: `Arc<Mutex<T>>`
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
