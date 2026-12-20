//! Lesson: threads (`thread::spawn`, `move`, `join`, scoped threads,
//! `Send` and `Sync`).
//!
//!     cargo test -p basics threads
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// --- Part A: spawn and join ---------------------------------------------------
//
// `thread::spawn(closure)` starts the closure on a NEW operating-system
// thread and returns at once with a `JoinHandle<T>`, where T is whatever
// the closure returns.
// `handle.join()` waits for the thread to finish and hands back its result.
fn add_in_thread(a: i32, b: i32) -> i32 {
    let handle: thread::JoinHandle<i32> = thread::spawn(move || a + b);
    // ... the current thread could do other work here, in parallel ...
    handle.join().unwrap()
}

// --- Part B: why `move`? ------------------------------------------------------
//
// A spawned thread may keep running AFTER the function that started it has
// returned. So it is not allowed to BORROW that function's local variables:
// they could be gone by then. Without `move` you get:
//
//     error[E0373]: closure may outlive the current function, but it borrows
//                   `numbers`, which is owned by the current function
//
// `move` makes the closure take OWNERSHIP of what it uses, so the thread
// carries its own data with it.
fn sum_in_thread(numbers: Vec<i32>) -> i32 {
    let handle = thread::spawn(move || numbers.iter().sum::<i32>());
    // `numbers` now belongs to the thread: using it here would not compile.
    handle.join().unwrap()
}

// --- Part C: many threads -------------------------------------------------------
//
// Start ALL the threads first and keep their handles. Only then join them.
// Joining in the same order you spawned keeps the results in order, even
// though the threads themselves may finish in any order.
fn squares_in_parallel(numbers: Vec<u64>) -> Vec<u64> {
    let handles: Vec<thread::JoinHandle<u64>> = numbers
        .into_iter()
        .map(|n| thread::spawn(move || n * n))
        .collect(); // <- collect HERE: this is what actually starts every thread

    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

// THE CLASSIC MISTAKE. Iterators are lazy: each item travels through the
// WHOLE chain before the next item starts. So this spawns one thread, waits
// for it, spawns the next, waits... It compiles, gives the right answer,
// and runs no faster than a plain loop.
fn squares_one_at_a_time(numbers: Vec<u64>) -> Vec<u64> {
    numbers
        .into_iter()
        .map(|n| thread::spawn(move || n * n))
        .map(|h| h.join().unwrap()) // waits before the next spawn!
        .collect()
}

// --- Part D: when a thread panics ------------------------------------------------
//
// A panic inside a spawned thread does NOT crash your program. It ends that
// thread only, and `join()` returns Err instead of Ok. (So far we used
// `.unwrap()` on it, which passes the panic on to the current thread.)
fn panics_are_contained() -> bool {
    let handle = thread::spawn(|| {
        panic!("something went wrong in the thread");
    });
    handle.join().is_err() // true: we caught it, and we are still running
}

// --- Part E: scoped threads ---------------------------------------------------------
//
// `thread::scope` starts threads that are GUARANTEED to finish before the
// scope ends. Because of that guarantee, they ARE allowed to borrow local
// data: no `move` of the data itself, no cloning, no `Vec` to give away.
fn total_words(texts: &[&str]) -> usize {
    thread::scope(|s| {
        let handles: Vec<_> = texts
            .iter()
            // `move` here only moves the reference `text`, not the text itself
            .map(|text| s.spawn(move || text.split_whitespace().count()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    }) // every thread has finished here, guaranteed
}

// Splitting one job into two halves.
fn max_of_halves(numbers: &[i32]) -> Option<i32> {
    let (left, right) = numbers.split_at(numbers.len() / 2);
    thread::scope(|s| {
        let a = s.spawn(|| left.iter().max().copied());
        let b = s.spawn(|| right.iter().max().copied());
        let (a, b) = (a.join().unwrap(), b.join().unwrap());
        a.max(b) // on two Options: None is smaller than any Some
    })
}

// --- Part F: Send and Sync ----------------------------------------------------------
//
// How does Rust stop two threads from corrupting the same data? Two traits,
// both implemented AUTOMATICALLY by the compiler:
//
//   Send: a value can be MOVED to another thread.
//   Sync: a value can be SHARED (as &T) between threads at the same time.
//
// Almost every type is both: numbers, String, Vec, your own structs.
// The rare exceptions are types that are unsafe to use from two threads:
//
//   Rc<T>       neither: its reference count is not thread-safe
//   RefCell<T>  Send, but not Sync
//
// `thread::spawn` requires its closure to be Send. So this does not compile:
//
//     let shared = std::rc::Rc::new(5);
//     thread::spawn(move || println!("{shared}"));
//     // error[E0277]: `Rc<i32>` cannot be sent between threads safely
//
// That is a data race caught at COMPILE time. Next lesson: `Arc`, the
// thread-safe Rc, and `Mutex` for data that threads change.
fn must_be_send<T: Send>() {}
fn must_be_sync<T: Sync>() {}

fn send_and_sync_checks() {
    must_be_send::<String>();
    must_be_send::<Vec<i32>>();
    must_be_sync::<String>();
    must_be_send::<std::sync::Arc<i32>>();
    // must_be_send::<std::rc::Rc<i32>>(); // remove the // to see the error
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
struct Pod {
    name: String,
    restarts: u32,
}

// Already written for you. Pretend each check talks to the cluster: it
// takes 200 ms. A pod is healthy with fewer than 5 restarts.
fn slow_check(pod: &Pod) -> bool {
    thread::sleep(Duration::from_millis(200));
    pod.restarts < 5
}

// Already written for you. Like slow_check, but instant, and it PANICS on
// a pod with an empty name.
fn strict_check(pod: &Pod) -> bool {
    if pod.name.is_empty() {
        panic!("pod has no name");
    }
    pod.restarts < 5
}

// 1. Add up all restarts on a background thread and return the total.
//    The thread must own the pods: look at `sum_in_thread`.
fn total_restarts_in_thread(pods: Vec<Pod>) -> u32 {
    let handle = thread::spawn(move || pods.iter().map(|p| p.restarts).sum::<u32>());
    handle.join().unwrap()
}

// 2. Start a `slow_check` of the pod on a new thread and return the handle
//    WITHOUT waiting. The thread's result is (pod name, healthy?).
fn start_check(pod: Pod) -> thread::JoinHandle<(String, bool)> {
    thread::spawn(move || {
        let healthy = slow_check(&pod);
        (pod.name, healthy)
    })
}

// 3. Check every pod IN PARALLEL using `start_check`, and return the
//    results in the same order as the pods.
//    The test times this: 4 pods must take about 200 ms, not 800 ms.
//    Watch out for the classic mistake in Part C.
fn check_all(pods: Vec<Pod>) -> Vec<(String, bool)> {
    let handles: Vec<_> = pods.into_iter().map(start_check).collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

// 4. The names of the UNHEALTHY pods, in order, checked in parallel with
//    `slow_check`. This time you only BORROW the pods, so use scoped
//    threads (`thread::scope`), like `total_words`.
//    Also timed: about 200 ms.
fn unhealthy(pods: &[Pod]) -> Vec<String> {
    thread::scope(|s| {
        let handles: Vec<_> = pods
            .iter()
            .map(|p| s.spawn(move || (p.name.clone(), slow_check(p))))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .filter(|(_, unhealthy)| !unhealthy)
            .map(|(name, _)| name)
            .collect()
    })
}

// 5. Add up restart counts by splitting the slice in two halves and summing
//    each half on its own scoped thread. Look at `max_of_halves`.
fn split_sum(restarts: &[u32]) -> u32 {
    let (left, right) = restarts.split_at(restarts.len() / 2);
    thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<u32>());
        let b = s.spawn(|| right.iter().sum::<u32>());
        a.join().unwrap() + b.join().unwrap()
    })
}

// 6. Count unhealthy pods (restarts >= 5) using `workers` scoped threads.
//    Give each thread one chunk of the slice with `pods.chunks(size)`.
//    The chunk size is the pod count divided by `workers`, rounded UP,
//    and at least 1 (`chunks(0)` panics). `workers` is always at least 1.
//      10 pods, 3 workers -> chunks of 4, 4, 2
//    Hint: `pods.len().div_ceil(workers).max(1)`
//    (Real code often uses `thread::available_parallelism()` for `workers`.)
fn count_unhealthy(pods: &[Pod], workers: usize) -> usize {
    let size = pods.len().div_ceil(workers).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = pods
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().filter(|p| p.restarts >= 5).count()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

// 7. Run `strict_check` on a new thread, so a panic cannot take us down.
//      the check returns normally -> Ok(its answer)
//      the check panics           -> Err("check panicked for pod '<name>'")
//    Hint: `join()` returns a Result. You learned the combinator that
//    replaces its error in the last lesson. The thread needs its own copy
//    of the pod, and you still need the name afterwards.
fn safe_check(pod: &Pod) -> Result<bool, String> {
    let copy = pod.clone();
    thread::spawn(move || strict_check(&copy))
        .join()
        .map_err(|_| format!("check panicked for pod '{}'", pod.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn pod(name: &str, restarts: u32) -> Pod {
        Pod {
            name: name.to_string(),
            restarts,
        }
    }

    fn sample() -> Vec<Pod> {
        vec![
            pod("web-1", 0),
            pod("web-2", 7),
            pod("db-1", 2),
            pod("cache", 9),
        ]
    }

    #[test]
    fn t0_worked_example() {
        assert_eq!(add_in_thread(2, 3), 5);
        assert_eq!(sum_in_thread(vec![1, 2, 3]), 6);
        assert_eq!(squares_in_parallel(vec![1, 2, 3]), vec![1, 4, 9]);
        assert_eq!(squares_one_at_a_time(vec![1, 2, 3]), vec![1, 4, 9]);
        assert!(panics_are_contained());
        assert_eq!(total_words(&["a b", "c d e", ""]), 5);
        assert_eq!(max_of_halves(&[3, 9, 1, 4]), Some(9));
        assert_eq!(max_of_halves(&[]), None);
        send_and_sync_checks();
    }

    #[test]
    fn t1_total_restarts_in_thread() {
        assert_eq!(total_restarts_in_thread(sample()), 18);
        assert_eq!(total_restarts_in_thread(vec![]), 0);
    }

    #[test]
    fn t2_start_check() {
        let handle = start_check(pod("web-2", 7));
        assert_eq!(handle.join().unwrap(), (String::from("web-2"), false));
    }

    #[test]
    fn t3_check_all() {
        let start = Instant::now();
        let results = check_all(sample());
        let took = start.elapsed();
        assert_eq!(
            results,
            vec![
                (String::from("web-1"), true),
                (String::from("web-2"), false),
                (String::from("db-1"), true),
                (String::from("cache"), false),
            ]
        );
        assert!(
            took < Duration::from_millis(600),
            "took {took:?}: are the checks running one after another?"
        );
    }

    #[test]
    fn t4_unhealthy() {
        let pods = sample();
        let start = Instant::now();
        let names = unhealthy(&pods);
        let took = start.elapsed();
        assert_eq!(names, vec!["web-2", "cache"]);
        assert!(
            took < Duration::from_millis(600),
            "took {took:?}: are the checks running one after another?"
        );
        assert_eq!(pods.len(), 4); // still ours: unhealthy only borrowed them
    }

    #[test]
    fn t5_split_sum() {
        assert_eq!(split_sum(&[1, 2, 3, 4, 5]), 15);
        assert_eq!(split_sum(&[7]), 7);
        assert_eq!(split_sum(&[]), 0);
    }

    #[test]
    fn t6_count_unhealthy() {
        let pods: Vec<Pod> = (0..10).map(|i| pod(&format!("p{i}"), i)).collect();
        // restarts 5, 6, 7, 8, 9 are unhealthy
        assert_eq!(count_unhealthy(&pods, 1), 5);
        assert_eq!(count_unhealthy(&pods, 3), 5);
        assert_eq!(count_unhealthy(&pods, 10), 5);
        assert_eq!(count_unhealthy(&pods, 50), 5);
        assert_eq!(count_unhealthy(&[], 4), 0);
    }

    #[test]
    fn t7_safe_check() {
        assert_eq!(safe_check(&pod("web-1", 0)), Ok(true));
        assert_eq!(safe_check(&pod("web-2", 7)), Ok(false));
        assert_eq!(
            safe_check(&pod("", 0)),
            Err(String::from("check panicked for pod ''"))
        );
    }
}
