# Rust learning roadmap

Goal: get from Rust basics to writing Kubernetes tools and controllers with kube-rs and Tokio.

Last updated: 2026-12-23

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
| `01-basics/` | `basics` | lessons done |
| `01-podcheck/` | `podcheck` | stage 1 mini-project, in progress |
| `02-ecosystem/` | not created yet | |
| `03-async-tokio/` | not created yet | |
| `04-kube/` | not created yet | |

Commands name the package: `cargo test -p basics warmup`, `cargo run -p basics`.

## Current position

**Next step: podcheck step 7 (run the checks in parallel with `--workers`)** in `01-podcheck/` (`cargo test -p podcheck`, `cargo run -p podcheck -- 01-podcheck/pods.txt`). See the podcheck section under stage 1.

Enums, `match`, and `Option` finished 2026-12-09. `Result` and `?` finished 2026-12-10. Collections finished 2026-12-14. Traits and generics finished 2026-12-17. Lifetimes finished 2026-12-18. Closures and iterators finished 2026-12-20. Trait objects and errors finished 2026-12-20. Combinators and patterns finished 2026-12-20. Threads finished 2026-12-20 (with AI help, see the help log). Concurrency patterns finished 2026-12-22 (with AI help, see the help log).

Warm-up finished 2026-12-09: ownership and borrowing are solid, no extra review needed.

## Help log

Lessons where the learner needed AI help to understand the concept or to write the answers.
Redo these from scratch (delete the answers, keep the tests) before relying on them.

| Date | Lesson | Help needed with | Redo before |
|---|---|---|---|
| 2026-12-20 | Threads (`threads.rs`) | understanding the concepts (`spawn`/`join`, `move`, scoped threads) and writing the answers. Same day: answered all 4 concept questions correctly (`move`, lazy iterators, cloning for a thread, `Rc` vs `Arc`), so the concepts are understood; the code still needs a solo redo | Stage 3 (async and Tokio) |
| 2026-12-22 | podcheck steps 2 and 3 | guided step by step: given the `main`/`run` shape and a skeleton for `parse_pods` with blanks to fill in; the learner wrote the code and fixed the review findings (hardcoded `line 4`, blank lines not skipped because of `starts_with(' ')` after `trim`, `i32` restarts, `< 4` field check). Reads the file, parses pods with line-numbered errors, moved into a `pod` module | not needed: the later podcheck steps build on it |
| 2026-12-22 | Concurrency patterns (`concurrency.rs`) | understanding the concepts, and writing the code for a few exercises. Reviewed: fixed a boundary bug in `stats` (`> 5` instead of `>= 5`). Explained correctly why `let next = rx.lock().unwrap().recv();` drops the `MutexGuard` at the end of the statement while `while let` holds it for the loop body. The code still needs a solo redo | Stage 3 (async and Tokio) |
| 2026-12-24 | podcheck step 4 | needed explanations of why `Check` is a trait, and of why a struct plus `Box<dyn Check>` lets different checks live in one `Vec`; the loop in `run()` explained; test cases suggested, including how to compare with an empty `Vec` (`Vec::<String>::new()`). The learner wrote the code and fixed the compiler and review findings: E0046 (missing trait methods), E0616 (private `Pod` fields, made `pub`), "expected bool, found ()" (missing return type and body), the `>=` boundary bug in `MaxRestarts`, a test missing `!`, `failed_checks` using `p.name` without `()`, and E0382 from a second loop moving `pods` | not needed: steps 5 to 7 build on it |
| 2026-12-27 | podcheck step 5 | the full step was too much at once, so it was split into 3 pieces with `???` skeletons (report loop, summary, exit codes) and then a skeleton for `report_line` and its tests; the learner wrote the code and fixed the review findings (`Ok(true)` exiting 2, `print!` instead of `eprintln!` for errors, `Ok`/`Some` mixed up, `Some("{}", ...)` without `format!`) | not needed: steps 6 and 7 build on it |
| 2027-01-01 | podcheck step 6 | the learner started the `config` module alone (`Config` struct design was good); asked how to handle several optional flags, so was given the `while let` + `match` loop shape with `???` blanks, a list of test inputs, and a skeleton for `in_namespace` + `filter`. The learner wrote the code and the tests (comparing exact error messages), and fixed the review findings (`ok_or(Err(USAGE))`, wrong `USAGE` text, hardcoded `MaxRestarts(3)`, needless `.clone()`). Claude made one fix on request: consistent quotes in the 3 flag error messages | not needed: step 7 builds on it |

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
- [ ] Mini-project: `podcheck` (`01-podcheck/`), a pod health checker CLI

### podcheck

Reads pods from a text file (`name namespace restarts phase` per line, `#` comments and blank lines
ignored), checks them, and prints a report. Only the standard library.

    podcheck <file> [--namespace NS] [--max-restarts N] [--workers N]

Defaults: all namespaces, max restarts 3, 4 workers. Checks: `running` (phase is `Running` or
`Succeeded`) and `restarts<=N`. Errors name the line (`error: line 3: restarts is not a number: 'x'`).
Exit codes: 0 all healthy, 1 some unhealthy, 2 bad arguments or bad file.

- [x] Step 1: package set up (2026-12-22)
- [x] Step 2: read the path from the arguments, read the file, usage and read errors with exit code 2 (2026-12-22)
- [x] Step 3: parse lines into `Pod`s with line-numbered errors, in a `pod` module, 9 tests (2026-12-23)
- [x] Step 4: checks as `Box<dyn Check>` in a `check` module (`IsRunning`, `MaxRestarts`, `failed_checks`), 10 tests (2026-12-24)
- [x] Step 5: report of unhealthy pods, summary line, exit codes 0/1/2 (`run() -> Result<bool, String>`), pure `report_line` with 3 tests (2026-12-27)
- [x] Step 6: flags in a `config` module (`Config`, `parse_args` with a `while let` + `match` loop, 7 tests); `--max-restarts` feeds `MaxRestarts`, `--namespace` filters pods with a pure `in_namespace` (3 tests); `--workers` is parsed but only used in step 7 (2027-01-01)
- [ ] Step 7: run the checks in parallel

In stage 2 the text format becomes YAML read with `serde`; in stage 4 the pods come from a real cluster.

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
