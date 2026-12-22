//! Lesson: concurrency patterns (`Arc`, `Mutex`, `RwLock`, atomics,
//! `mpsc` channels, a worker pool, deadlocks).
//!
//!     cargo test -p basics concurrency
//!
//! Do the threads lesson first. Read the worked example, then replace each
//! `todo!()`.
#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------
//
// Two ways for threads to work together:
//   1. SHARE memory, and take turns changing it (Arc + Mutex / RwLock / atomics)
//   2. SEND messages, and share nothing (channels)
// Rust makes both safe. Parts A to D are sharing; E and F are messages.

// --- Part A: Arc, shared ownership ----------------------------------------------
//
// `thread::spawn` needs the closure to OWN its data. But what if several
// threads need the SAME data? Cloning a big Vec for each one is wasteful.
//
// `Arc<T>` ("atomically reference counted") puts T on the heap ONCE.
// `Arc::clone(&a)` copies only the pointer and adds 1 to a counter. When
// the last Arc is dropped, T is freed. It is the thread-safe version of Rc.
fn arc_demo() -> Vec<i32> {
    let data = Arc::new(vec![1, 2, 3]);

    let extra = Arc::clone(&data);
    assert_eq!(Arc::strong_count(&data), 2); // two owners, one Vec
    drop(extra);
    assert_eq!(Arc::strong_count(&data), 1);

    let handles: Vec<_> = (0..3)
        .map(|i| {
            let data = Arc::clone(&data); // each thread gets its own pointer
            thread::spawn(move || data[i] * 10)
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}
// An Arc only gives SHARED (read-only) access. `data.push(4)` would not
// compile: "cannot borrow data in an `Arc` as mutable". To change shared
// data, put a lock inside: Arc<Mutex<T>>.

// --- Part B: Mutex, one at a time ------------------------------------------------
//
// `Mutex<T>` ("mutual exclusion") guards a value. `.lock()` waits until no
// other thread holds the lock, then returns a GUARD that acts like &mut T.
// When the guard is dropped, the lock is released. You cannot forget to
// unlock, and you cannot reach the data without locking.
fn mutex_counter() -> u32 {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..10)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                let mut n = counter.lock().unwrap();
                *n += 1;
            }) // the guard `n` is dropped here, which unlocks
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let total = *counter.lock().unwrap();
    total
}
// Why `.lock().unwrap()`? If a thread PANICS while holding the lock, the
// data might be half-changed, so the Mutex becomes "poisoned" and every
// later `.lock()` returns Err. Unwrapping passes that panic on, which is
// the usual choice.
//
// Keep the lock for as SHORT a time as possible: every other thread that
// wants it is waiting.

// With SCOPED threads you do not even need Arc: the threads can borrow
// the Mutex directly, because they finish before it goes away.
fn long_words_upper(words: &[&str]) -> Vec<String> {
    let found = Mutex::new(Vec::new());
    thread::scope(|s| {
        for word in words {
            // `move` is needed to give each thread its own `word`, but we
            // must not move `found` itself. So we move a REFERENCE to it:
            let found = &found;
            s.spawn(move || {
                if word.len() > 3 {
                    found.lock().unwrap().push(word.to_uppercase());
                }
            });
        }
    });
    // No threads are left, so take the Vec out of the Mutex for good.
    let mut found = found.into_inner().unwrap();
    found.sort(); // threads finish in any order: sort for a stable result
    found
}

// --- Part C: RwLock, many readers OR one writer -------------------------------
//
// A Mutex lets one thread in at a time, even if all of them only read.
// `RwLock<T>` allows MANY readers at once (`.read()`), or ONE writer
// (`.write()`) with nobody else. Good for data read often, changed rarely,
// like configuration or a cache.
fn rwlock_demo() -> u32 {
    let version = RwLock::new(1);
    {
        let r1 = version.read().unwrap();
        let r2 = version.read().unwrap(); // a second reader at the same time: fine
        assert_eq!(*r1 + *r2, 2);
    } // both read guards dropped here
    {
        let mut w = version.write().unwrap(); // waits until no readers are left
        *w += 1;
    }
    let v = *version.read().unwrap();
    v
}

// Notice what the lock gives us: a method with `&self`, not `&mut self`,
// can still change data. This is called INTERIOR MUTABILITY, and it is how
// a struct is shared between threads (kube-rs's cache works like this).
struct Settings {
    values: RwLock<HashMap<String, String>>,
}

impl Settings {
    fn get(&self, key: &str) -> Option<String> {
        self.values.read().unwrap().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) {
        self.values
            .write()
            .unwrap()
            .insert(key.to_string(), value.to_string());
    }
}

// --- Part D: atomics, a lock-free counter -----------------------------------------
//
// For a single number, a whole Mutex is more than you need. `AtomicU32`
// (and AtomicUsize, AtomicBool, ...) can be changed from many threads with
// no lock at all, using special CPU instructions.
fn count_even(numbers: &[i32]) -> u32 {
    let evens = AtomicU32::new(0);
    thread::scope(|s| {
        for chunk in numbers.chunks(2) {
            let evens = &evens;
            s.spawn(move || {
                for n in chunk {
                    if n % 2 == 0 {
                        evens.fetch_add(1, Ordering::Relaxed); // += 1, safely
                    }
                }
            });
        }
    });
    evens.load(Ordering::Relaxed)
}
// `Ordering::Relaxed` is right for a simple counter. The other orderings
// matter when an atomic guards OTHER data. That is advanced; you rarely
// need it.

// --- Part E: channels, sharing by sending -------------------------------------------
//
// `mpsc::channel()` returns a (Sender, Receiver) pair: a one-way pipe.
// mpsc = "multiple producer, single consumer": the Sender can be cloned
// for many threads, and there is one Receiver.
fn channel_demo() -> Vec<String> {
    let (tx, rx) = mpsc::channel::<String>();
    for id in 1..=3 {
        let tx = tx.clone(); // one Sender per thread
        thread::spawn(move || {
            tx.send(format!("hello from {id}")).unwrap();
        }); // this thread's Sender is dropped when it ends
    }
    // VERY IMPORTANT: drop our own Sender. Looping over `rx` only ends once
    // EVERY Sender is gone. Forget this line and the loop waits forever.
    drop(tx);

    let mut got: Vec<String> = rx.into_iter().collect(); // or: for msg in rx { ... }
    got.sort(); // arrival order is not fixed
    got
}

// --- Part F: a worker pool --------------------------------------------------------------
//
// One thread per job is fine for 4 jobs, but not for 10,000. A pool starts
// a FIXED number of workers that take jobs from a shared queue.
//
// A Receiver cannot be cloned, so the workers share it as
// Arc<Mutex<Receiver<_>>>: whichever worker gets the lock takes the next job.
fn squares_with_pool(jobs: Vec<u64>, workers: usize) -> Vec<u64> {
    let (job_tx, job_rx) = mpsc::channel::<u64>();
    let (result_tx, result_rx) = mpsc::channel::<u64>();
    let job_rx = Arc::new(Mutex::new(job_rx));

    let mut handles = Vec::new();
    for _ in 0..workers {
        let job_rx = Arc::clone(&job_rx);
        let result_tx = result_tx.clone();
        handles.push(thread::spawn(move || {
            loop {
                // Take the lock ONLY to receive. The guard is a temporary, so it
                // is dropped at the end of this statement, before the job runs.
                let next = job_rx.lock().unwrap().recv();
                // Err means "channel closed and empty": no more jobs, stop.
                let Ok(n) = next else { break };
                result_tx.send(n * n).unwrap();
            }
        }));
    }
    drop(result_tx); // only the workers' Senders remain

    for job in jobs {
        job_tx.send(job).unwrap();
    }
    drop(job_tx); // closing the job channel is how the workers learn to stop

    for h in handles {
        h.join().unwrap();
    }
    let mut results: Vec<u64> = result_rx.into_iter().collect();
    results.sort();
    results
}
// THE CLASSIC POOL MISTAKE:
//
//     while let Ok(n) = job_rx.lock().unwrap().recv() {
//         // the lock guard is STILL HELD during this whole body!
//     }
//
// A `while let` keeps the temporaries of its condition alive until the end
// of each loop body. So the worker holds the lock while it works, and the
// other workers wait: the pool runs one job at a time.

// --- Part G: deadlocks -----------------------------------------------------------------
//
// Rust prevents DATA RACES at compile time. It does NOT prevent DEADLOCKS,
// where threads wait for each other forever:
//
//     thread 1: let a = first.lock();   then   let b = second.lock();
//     thread 2: let b = second.lock();  then   let a = first.lock();
//
// Each holds one lock and waits for the other's. Nothing moves, nothing
// crashes, the program just hangs. Rules that avoid this:
//   1. Hold a lock as briefly as possible (Part B).
//   2. If you need two locks, ALWAYS take them in the same order everywhere.
//   3. Never wait for something (join, recv, another lock) while holding a
//      lock, unless you are sure about rule 2.
//   4. Prefer channels when threads mostly hand work to each other.
// (There is no test for this one: a test that deadlocks would hang!)

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
struct Pod {
    name: String,
    namespace: String,
    restarts: u32,
}

// Already written for you: a check that takes 200 ms.
// A pod is healthy with fewer than 5 restarts.
fn slow_check(pod: &Pod) -> bool {
    thread::sleep(Duration::from_millis(200));
    pod.restarts < 5
}

// 1. Compute three things, each on its OWN `thread::spawn` thread, all
//    sharing ONE list of pods through an Arc (do not clone the Vec):
//      (number of healthy pods, number of unhealthy pods, total restarts)
//    Healthy means fewer than 5 restarts.
fn stats(pods: Vec<Pod>) -> (usize, usize, u32) {
    let pods = Arc::new(pods);

    // thread1 Count healthy pods
    let p = Arc::clone(&pods);
    let healthy = thread::spawn(move || p.iter().filter(|pod| pod.restarts < 5).count());

    //thread2 Count unhealthy pods
    let p = Arc::clone(&pods);
    let unhealthy = thread::spawn(move || p.iter().filter(|pod| pod.restarts >= 5).count());

    //thread3 total restarts
    let p = Arc::clone(&pods);
    let restarts = thread::spawn(move || p.iter().map(|pod| pod.restarts).sum::<u32>());
    (
        healthy.join().unwrap(),
        unhealthy.join().unwrap(),
        restarts.join().unwrap(),
    )
}

// 2. Start one `thread::spawn` thread per pod. Each pushes
//    "checked <name>" into a shared Arc<Mutex<Vec<String>>>.
//    Return the messages SORTED.
//    Hint: after joining, `let log = log.lock().unwrap().clone();` works.
//    (Or try `Arc::into_inner(log)`: it gives back the Mutex once you hold
//    the LAST Arc.)
fn checked_log(pods: Vec<Pod>) -> Vec<String> {
    let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let handles: Vec<_> = pods
        .into_iter()
        .map(|pod| {
            let log = Arc::clone(&log);
            thread::spawn(move || {
                log.lock().unwrap().push(format!("checked {}", pod.name));
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let mut log: Vec<String> = log.lock().unwrap().clone();
    log.sort();
    log
}

// 3. Count pods per namespace with one SCOPED thread per pod, all adding
//    to one Mutex<HashMap<String, usize>>. No Arc needed: look at
//    `long_words_upper`.
fn per_namespace(pods: &[Pod]) -> HashMap<String, usize> {
    let namespace_name: Mutex<HashMap<String, usize>> = Mutex::new(HashMap::new());
    thread::scope(|s| {
        for pod in pods {
            let namespace_name = &namespace_name;
            s.spawn(move || {
                *namespace_name
                    .lock()
                    .unwrap()
                    .entry(pod.namespace.clone())
                    .or_insert(0) += 1;
            });
        }
    });
    namespace_name.into_inner().unwrap()
}

// 4. Add up all restarts with an AtomicU32, using `workers` scoped threads,
//    each working on one chunk. Chunk size: as in the threads lesson,
//    `pods.len().div_ceil(workers).max(1)`. `workers` is at least 1.
fn total_restarts_atomic(pods: &[Pod], workers: usize) -> u32 {
    let counts = AtomicU32::new(0);
    let size: usize = pods.len().div_ceil(workers).max(1);
    thread::scope(|s| {
        for chunk in pods.chunks(size) {
            let counts = &counts;
            s.spawn(move || {
                for n in chunk {
                    counts.fetch_add(n.restarts, Ordering::Relaxed);
                }
            });
        }
    });
    counts.load(Ordering::Relaxed)
}

// 5. A cache that many threads can read and update at the same time.
//    Every method takes `&self`: the RwLock inside makes that possible.
//    Look at `Settings` in the worked example.
struct RestartCache {
    counts: RwLock<HashMap<String, u32>>,
}

impl RestartCache {
    // An empty cache.
    fn new() -> RestartCache {
        RestartCache {
            counts: RwLock::new(HashMap::new()),
        }
    }

    // The restart count for this pod, or None if it was never recorded.
    // Use a READ lock.
    fn get(&self, name: &str) -> Option<u32> {
        self.counts.read().unwrap().get(name).cloned()
    }

    // Add 1 to this pod's count (starting from 0 if it is new).
    // Use a WRITE lock, and the `entry` API from the collections lesson.
    fn record(&self, name: &str) {
        *self
            .counts
            .write()
            .unwrap()
            .entry(name.to_string())
            .or_insert(0) += 1
    }
}

// 6. Check every pod in parallel, one thread per pod. Instead of sharing
//    anything, each thread SENDS (name, slow_check result) down a channel.
//    Return the results sorted by name. Timed: about 200 ms.
//    Don't forget what Part E says about dropping the Sender!
fn check_via_channel(pods: Vec<Pod>) -> Vec<(String, bool)> {
    let (tx, rx) = mpsc::channel();
    for pod in pods {
        let tx = tx.clone(); // one sender per thread
        thread::spawn(move || {
            let ok = slow_check(&pod);
            tx.send((pod.name, ok))
        });
    }
    drop(tx);
    let mut got: Vec<(String, bool)> = rx.into_iter().collect();
    got.sort();
    got
}

// 7. A worker pool: exactly `workers` threads take pods from a job channel
//    and run `slow_check` on each. Return the names of the UNHEALTHY pods,
//    sorted. Build it like `squares_with_pool`.
//    Timed: 8 pods with 4 workers is 2 rounds of 200 ms, so about 400 ms.
//    Much faster means you started more than `workers` threads; much
//    slower means the workers take turns (see THE CLASSIC POOL MISTAKE).
//    Hint: a worker can send `Some(name)` or `None`, or only send for the
//    unhealthy pods.
fn unhealthy_with_pool(pods: Vec<Pod>, workers: usize) -> Vec<String> {
    let (job_tx, job_rx) = mpsc::channel::<Pod>();
    let (result_tx, result_rx) = mpsc::channel::<String>();
    let job_rx = Arc::new(Mutex::new(job_rx));

    let mut handles = Vec::new();
    for _ in 0..workers {
        let job_rx = Arc::clone(&job_rx);
        let result_tx = result_tx.clone();
        handles.push(thread::spawn(move || {
            loop {
                let next = job_rx.lock().unwrap().recv();
                let Ok(pod) = next else { break };
                if !slow_check(&pod) {
                    result_tx.send(pod.name).unwrap();
                }
            }
        }));
    }
    drop(result_tx);

    for pod in pods {
        job_tx.send(pod).unwrap();
    }
    drop(job_tx);
    for h in handles {
        h.join().unwrap();
    }
    let mut unhealthy: Vec<String> = result_rx.into_iter().collect();
    unhealthy.sort();
    unhealthy
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn pod(name: &str, namespace: &str, restarts: u32) -> Pod {
        Pod {
            name: name.to_string(),
            namespace: namespace.to_string(),
            restarts,
        }
    }

    fn sample() -> Vec<Pod> {
        vec![
            pod("web-1", "shop", 0),
            pod("web-2", "shop", 7),
            pod("db-1", "data", 2),
            pod("cache", "data", 9),
            pod("dns", "kube-system", 1),
        ]
    }

    #[test]
    fn t0_worked_example() {
        assert_eq!(arc_demo(), vec![10, 20, 30]);
        assert_eq!(mutex_counter(), 10);
        assert_eq!(
            long_words_upper(&["pod", "node", "rust", "a"]),
            vec!["NODE", "RUST"]
        );
        assert_eq!(rwlock_demo(), 2);

        let settings = Settings {
            values: RwLock::new(HashMap::new()),
        };
        settings.set("mode", "fast"); // `settings` is not even `mut`
        assert_eq!(settings.get("mode"), Some(String::from("fast")));
        assert_eq!(settings.get("other"), None);

        assert_eq!(count_even(&[1, 2, 3, 4, 6]), 3);
        assert_eq!(
            channel_demo(),
            vec!["hello from 1", "hello from 2", "hello from 3"]
        );
        assert_eq!(squares_with_pool(vec![3, 1, 2], 2), vec![1, 4, 9]);
    }

    #[test]
    fn t1_stats() {
        assert_eq!(stats(sample()), (3, 2, 19));
        assert_eq!(stats(vec![pod("flaky", "shop", 5)]), (0, 1, 5));
        assert_eq!(stats(vec![]), (0, 0, 0));
    }

    #[test]
    fn t2_checked_log() {
        assert_eq!(
            checked_log(sample()),
            vec![
                "checked cache",
                "checked db-1",
                "checked dns",
                "checked web-1",
                "checked web-2"
            ]
        );
        assert_eq!(checked_log(vec![]), Vec::<String>::new());
    }

    #[test]
    fn t3_per_namespace() {
        let counts = per_namespace(&sample());
        assert_eq!(counts.len(), 3);
        assert_eq!(counts.get("shop"), Some(&2));
        assert_eq!(counts.get("data"), Some(&2));
        assert_eq!(counts.get("kube-system"), Some(&1));
    }

    #[test]
    fn t4_total_restarts_atomic() {
        let pods: Vec<Pod> = (0..100).map(|i| pod(&format!("p{i}"), "ns", i)).collect();
        assert_eq!(total_restarts_atomic(&pods, 1), 4950);
        assert_eq!(total_restarts_atomic(&pods, 7), 4950);
        assert_eq!(total_restarts_atomic(&pods, 500), 4950);
        assert_eq!(total_restarts_atomic(&[], 3), 0);
    }

    #[test]
    fn t5_restart_cache() {
        let cache = RestartCache::new();
        assert_eq!(cache.get("web"), None);

        // 4 threads each record 25 restarts for "web", at the same time.
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..25 {
                        cache.record("web");
                    }
                });
            }
        });
        cache.record("db");

        assert_eq!(cache.get("web"), Some(100));
        assert_eq!(cache.get("db"), Some(1));
        assert_eq!(cache.get("missing"), None);
    }

    #[test]
    fn t6_check_via_channel() {
        let start = Instant::now();
        let results = check_via_channel(sample());
        let took = start.elapsed();
        assert_eq!(
            results,
            vec![
                (String::from("cache"), false),
                (String::from("db-1"), true),
                (String::from("dns"), true),
                (String::from("web-1"), true),
                (String::from("web-2"), false),
            ]
        );
        assert!(
            took < Duration::from_millis(600),
            "took {took:?}: are the checks running one after another?"
        );
    }

    #[test]
    fn t7_unhealthy_with_pool() {
        let pods: Vec<Pod> = (0..8).map(|i| pod(&format!("p{i}"), "ns", i)).collect();
        let start = Instant::now();
        let names = unhealthy_with_pool(pods, 4);
        let took = start.elapsed();
        assert_eq!(names, vec!["p5", "p6", "p7"]);
        assert!(
            took >= Duration::from_millis(350),
            "took {took:?}: too fast, did you start more than 4 threads?"
        );
        assert!(
            took < Duration::from_millis(750),
            "took {took:?}: too slow, are the workers taking turns?"
        );

        assert_eq!(unhealthy_with_pool(vec![], 3), Vec::<String>::new());
    }
}
