//! Lesson: closures and iterators.
//!
//!     cargo test -p basics iterators
//!
//! Read the worked example first, then replace each `todo!()`.
//! Rule for this lesson: no `for` loops in exercises 3 to 8.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// A CLOSURE is a function written inline, without a name.
//   |parameters| body
// Types are usually worked out for you.
fn closure_basics() -> (i32, i32) {
    let double = |x| x * 2; // like: fn double(x: i32) -> i32 { x * 2 }
    let add = |a, b| a + b;

    // Unlike a normal fn, a closure can use variables from around it.
    // This is called CAPTURING.
    let bonus = 10;
    let add_bonus = |x| x + bonus;

    (double(4), add(1, 2) + add_bonus(0))
}

// A function can take a closure as a parameter.
// `impl Fn(i32) -> bool` means "anything callable with an i32 that returns bool".
fn count_where(numbers: &[i32], test: impl Fn(i32) -> bool) -> usize {
    let mut count = 0;
    for &n in numbers {
        if test(n) {
            count += 1;
        }
    }
    count
}

// A function can also RETURN a closure. `move` makes the closure take
// ownership of what it captures (here `min`), so it can outlive this function.
fn at_least(min: i32) -> impl Fn(i32) -> bool {
    move |x| x >= min
}

// An ITERATOR produces items one at a time. `.iter()` on a Vec or slice
// gives an iterator of references. You then chain methods on it:
//
//   ADAPTERS turn one iterator into another (and do nothing by themselves):
//     .map(|x| ...)      change each item
//     .filter(|x| ...)   keep the items where the closure returns true
//
//   CONSUMERS run the chain and produce a final value:
//     .collect()         gather into a Vec (or String, HashMap, ...)
//     .sum()  .count()   add up / count
//     .find(|x| ...)     first match, as an Option
//     .any(|x| ...)      true if at least one matches
//     .all(|x| ...)      true if every item matches
//     .max_by_key(|x| ...)   the item with the largest key, as an Option
fn iterator_basics(words: &[&str]) -> (Vec<usize>, Vec<String>, usize, bool) {
    // map: each word -> its length
    let lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();

    // filter then map, chained. Read it top to bottom like a pipeline.
    let long_upper: Vec<String> = words
        .iter()
        .filter(|w| w.len() > 3)
        .map(|w| w.to_uppercase())
        .collect();

    // sum needs to know the number type: here from the annotation.
    let total: usize = words.iter().map(|w| w.len()).sum();

    let has_empty = words.iter().any(|w| w.is_empty());

    (lengths, long_upper, total, has_empty)
}

// The loop you wrote many times in earlier lessons...
fn find_long_loop<'a>(words: &'a [String], min: usize) -> Option<&'a String> {
    for word in words {
        if word.len() >= min {
            return Some(word);
        }
    }
    None
}

// ...is one line with an iterator.
fn find_long<'a>(words: &'a [String], min: usize) -> Option<&'a String> {
    words.iter().find(|w| w.len() >= min)
}

// Sorting is not an iterator method: collect into a Vec first, then sort it.
fn sorted_by_length(words: &[&str]) -> Vec<String> {
    let mut result: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    result.sort_by_key(|w| w.len());
    result
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
struct Pod {
    name: String,
    namespace: String,
    restarts: u32,
    running: bool,
}

// 1. Call `f` on `x`, then call `f` again on the result.
//      apply_twice(|n| n + 3, 10) -> 16
fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

// 2. Return a closure that answers: "has this pod restarted MORE than
//    `limit` times?" Look at `at_least` in the worked example.
fn restarted_more_than(limit: u32) -> impl Fn(&Pod) -> bool {
    // Replace this whole closure. It is only here so the file compiles.
    move |_pod| _pod.restarts > limit
}

// 3. The names of all pods. Use `.iter()`, `.map(...)`, `.collect()`.
fn names(pods: &[Pod]) -> Vec<String> {
    let pod_names: Vec<String> = pods.iter().map(|p| p.name.clone().to_string()).collect();
    pod_names
}

// 4. The pods that are running AND in the given namespace.
//    The result holds references into `pods`, so it carries `'a`.
fn running_in<'a>(pods: &'a [Pod], namespace: &str) -> Vec<&'a Pod> {
    let running_pods: Vec<&Pod> = pods
        .iter()
        .filter(|p| p.namespace == namespace && p.running)
        .collect();
    running_pods
}

// 5a. Add up all restarts. Use `.map(...)` and `.sum()`.
fn total_restarts(pods: &[Pod]) -> u32 {
    let total: u32 = pods.iter().map(|p| p.restarts).sum();
    total
}

// 5b. True if every pod is running. An empty list counts as healthy.
fn all_running(pods: &[Pod]) -> bool {
    pods.iter().all(|p| p.running)
}

// 6. Find the pod with this name.
fn find_pod<'a>(pods: &'a [Pod], name: &str) -> Option<&'a Pod> {
    pods.iter().find(|p| p.name == name)
}

// 7. The pod with the most restarts, or None if the list is empty.
//    Hint: `.max_by_key(...)`.
fn noisiest(pods: &[Pod]) -> Option<&Pod> {
    pods.iter().max_by_key(|p| p.restarts)
}

// 8. A restart report: only pods with at least one restart, ordered from
//    most restarts to fewest, each formatted as "name: count".
//      -> ["db-1: 7", "web-2: 4", "web-1: 2"]
//    Hints: filter and collect into a Vec<&Pod>, sort it, then map and
//    collect again. To sort descending, either
//      `.sort_by_key(|p| std::cmp::Reverse(p.restarts))`  or
//      `.sort_by(|a, b| b.restarts.cmp(&a.restarts))`.
fn restart_report(pods: &[Pod]) -> Vec<String> {
    let mut restarts_pods: Vec<&Pod> = pods.iter().filter(|p| p.restarts > 0).collect();
    restarts_pods.sort_by_key(|p| std::cmp::Reverse(p.restarts));
    let restarts_strings: Vec<String> = restarts_pods
        .iter()
        .map(|p| format!("{}: {}", p.name, p.restarts))
        .collect();
    restarts_strings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod(name: &str, namespace: &str, restarts: u32, running: bool) -> Pod {
        Pod {
            name: name.to_string(),
            namespace: namespace.to_string(),
            restarts,
            running,
        }
    }

    fn sample() -> Vec<Pod> {
        vec![
            pod("web-1", "shop", 2, true),
            pod("web-2", "shop", 4, false),
            pod("db-1", "data", 7, true),
            pod("dns", "kube-system", 0, true),
        ]
    }

    #[test]
    fn t0_worked_example() {
        assert_eq!(closure_basics(), (8, 13));
        assert_eq!(count_where(&[1, 5, 8, 12], |n| n > 4), 3);
        assert_eq!(count_where(&[1, 5, 8, 12], at_least(8)), 2);

        let (lengths, long_upper, total, has_empty) = iterator_basics(&["pod", "service", "node"]);
        assert_eq!(lengths, vec![3, 7, 4]);
        assert_eq!(long_upper, vec!["SERVICE", "NODE"]);
        assert_eq!(total, 14);
        assert!(!has_empty);

        let words = vec![
            String::from("a"),
            String::from("kube"),
            String::from("rust"),
        ];
        assert_eq!(find_long(&words, 4), find_long_loop(&words, 4));
        assert_eq!(find_long(&words, 9), None);
        assert_eq!(
            sorted_by_length(&["kube", "a", "rs"]),
            vec!["a", "rs", "kube"]
        );
    }

    #[test]
    fn t1_apply_twice() {
        assert_eq!(apply_twice(|n| n + 3, 10), 16);
        assert_eq!(apply_twice(|n| n * n, 3), 81);
    }

    #[test]
    fn t2_restarted_more_than() {
        let noisy = restarted_more_than(3);
        assert!(noisy(&pod("a", "x", 4, true)));
        assert!(!noisy(&pod("b", "x", 3, true)));
        assert!(!noisy(&pod("c", "x", 0, true)));
    }

    #[test]
    fn t3_names() {
        assert_eq!(names(&sample()), vec!["web-1", "web-2", "db-1", "dns"]);
        assert_eq!(names(&[]), Vec::<String>::new());
    }

    #[test]
    fn t4_running_in() {
        let pods = sample();
        assert_eq!(running_in(&pods, "shop"), vec![&pods[0]]);
        assert_eq!(running_in(&pods, "data"), vec![&pods[2]]);
        assert_eq!(running_in(&pods, "nowhere"), Vec::<&Pod>::new());
    }

    #[test]
    fn t5_totals() {
        assert_eq!(total_restarts(&sample()), 13);
        assert_eq!(total_restarts(&[]), 0);
        assert!(!all_running(&sample()));
        assert!(all_running(&sample()[2..]));
        assert!(all_running(&[]));
    }

    #[test]
    fn t6_find_pod() {
        let pods = sample();
        assert_eq!(find_pod(&pods, "db-1"), Some(&pods[2]));
        assert_eq!(find_pod(&pods, "cache"), None);
    }

    #[test]
    fn t7_noisiest() {
        let pods = sample();
        assert_eq!(noisiest(&pods), Some(&pods[2]));
        assert_eq!(noisiest(&[]), None);
    }

    #[test]
    fn t8_restart_report() {
        assert_eq!(
            restart_report(&sample()),
            vec!["db-1: 7", "web-2: 4", "web-1: 2"]
        );
        assert_eq!(restart_report(&[]), Vec::<String>::new());
    }
}
