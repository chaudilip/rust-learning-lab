//! Lesson: collections (`Vec`, `String`, `HashMap`).
//!
//!     cargo test -p basics collections
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// Vec<T>: a growable list. `&[T]` (a slice) is a borrowed view of one,
// the same way `&str` is a borrowed view of a String.
fn vec_basics() -> Vec<i32> {
    let mut numbers = Vec::new(); // empty, type decided by what you push
    numbers.push(10);
    numbers.push(20);
    numbers.push(30);

    let _also = vec![1, 2, 3]; // the vec! macro builds one in place

    let _first = numbers[0]; // indexing: PANICS if out of range
    let _maybe = numbers.get(99); // .get returns Option<&i32>: None here

    numbers
}

// Three ways to loop, matching the three kinds of borrowing:
fn loops(mut scores: Vec<u32>) -> u32 {
    // 1. `&scores`: read each item (item is &u32)
    let mut total = 0;
    for score in &scores {
        total += score;
    }

    // 2. `&mut scores`: change each item in place (item is &mut u32)
    for score in &mut scores {
        *score += 1; // `*` reaches through the reference
    }

    // 3. `scores` with no &: takes ownership, the Vec is used up afterwards
    for score in scores {
        total += score;
    }

    total
}

// Building a new Vec from an old one.
fn long_words(words: &[&str]) -> Vec<String> {
    let mut result = Vec::new();
    for word in words {
        if word.len() > 3 {
            result.push(word.to_string());
        }
    }
    result
}

// HashMap<K, V>: key -> value lookup.
fn map_basics() -> HashMap<String, u32> {
    let mut stock = HashMap::new();
    stock.insert(String::from("apple"), 3);
    stock.insert(String::from("pear"), 5);

    // .get returns Option<&V>, because the key may not exist.
    let _apples = stock.get("apple"); // Some(&3)
    let _plums = stock.get("plum"); // None

    stock
}

// Counting things: the `entry` API.
// `entry(key).or_insert(0)` gives a `&mut` to the value for that key,
// inserting 0 first if the key was missing.
fn count_letters(text: &str) -> HashMap<char, u32> {
    let mut counts = HashMap::new();
    for ch in text.chars() {
        *counts.entry(ch).or_insert(0) += 1;
    }
    counts
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
struct Pod {
    name: String,
    namespace: String,
    restarts: u32,
}

// 1. Return the names of all pods, in order.
//    Hint: `pod.name` is a String owned by the pod. You only have `&Pod`,
//    so you can't move it out. `.clone()` makes a copy you own.
fn names(pods: &[Pod]) -> Vec<String> {
    let mut pod_names = Vec::new();
    for pod in pods {
        pod_names.push(pod.name.clone())
    }
    pod_names
}

// 2. Add up the restarts of every pod.
fn total_restarts(pods: &[Pod]) -> u32 {
    let mut total: u32 = 0;
    for pod in pods {
        total += pod.restarts;
    }
    total
}

// 3. Return a reference to the pod with the most restarts, or None if the
//    list is empty. If two pods tie, return the one that comes first.
//    Hint: keep a variable of type Option<&Pod> that starts as None.
fn most_restarted(pods: &[Pod]) -> Option<&Pod> {
    let mut best: Option<&Pod> = None;
    for pod in pods {
        match best {
            None => best = Some(pod),
            Some(current) => {
                if pod.restarts > current.restarts {
                    best = Some(pod)
                }
            }
        }
    }
    best
}

// 4. Find the pod called `name` and add 1 to its restarts.
//    Return true if it was found, false if not.
//    Hint: this needs the `&mut` kind of loop.
fn record_restart(pods: &mut Vec<Pod>, name: &str) -> bool {
    for pod in pods {
        if pod.name == name {
            pod.restarts += 1;
            return true;
        }
    }
    false
}

// 5. Count how many pods are in each namespace.
//    Hint: the `entry` API from the worked example.
fn count_by_namespace(pods: &[Pod]) -> HashMap<String, u32> {
    let mut pods_hash = HashMap::new();
    for pod in pods {
        *pods_hash.entry(pod.namespace.clone()).or_insert(0) += 1;
    }
    pods_hash
}

// 6. Turn labels into a Kubernetes selector string, sorted by key:
//      {"tier": "web", "app": "shop"} -> "app=shop,tier=web"
//      {}                              -> ""
//    A HashMap has NO fixed order, so you must sort.
//    Hints: `for (key, value) in labels` loops over the pairs.
//           Build a Vec<String> of "key=value" parts, call `.sort()` on it,
//           then `.join(",")` turns it into one String.
fn selector(labels: &HashMap<String, String>) -> String {
    let mut pairs: Vec<String> = Vec::new();
    for (key, value) in labels {
        pairs.push(format!("{}={}", key, value))
    }
    pairs.sort();
    pairs.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod(name: &str, namespace: &str, restarts: u32) -> Pod {
        Pod {
            name: name.to_string(),
            namespace: namespace.to_string(),
            restarts,
        }
    }

    fn sample() -> Vec<Pod> {
        vec![
            pod("web-1", "shop", 2),
            pod("web-2", "shop", 7),
            pod("db-1", "data", 7),
            pod("dns", "kube-system", 0),
        ]
    }

    #[test]
    fn t0_worked_example() {
        assert_eq!(vec_basics(), vec![10, 20, 30]);
        assert_eq!(loops(vec![1, 2]), 3 + 5);
        assert_eq!(
            long_words(&["a", "pods", "of", "rust"]),
            vec!["pods", "rust"]
        );
        assert_eq!(map_basics().get("pear"), Some(&5));
        assert_eq!(count_letters("hello").get(&'l'), Some(&2));
    }

    #[test]
    fn t1_names() {
        assert_eq!(names(&sample()), vec!["web-1", "web-2", "db-1", "dns"]);
        assert_eq!(names(&[]), Vec::<String>::new());
    }

    #[test]
    fn t2_total_restarts() {
        assert_eq!(total_restarts(&sample()), 16);
        assert_eq!(total_restarts(&[]), 0);
    }

    #[test]
    fn t3_most_restarted() {
        let pods = sample();
        assert_eq!(most_restarted(&pods), Some(&pods[1]));
        assert_eq!(most_restarted(&[]), None);
    }

    #[test]
    fn t4_record_restart() {
        let mut pods = sample();
        assert!(record_restart(&mut pods, "dns"));
        assert_eq!(pods[3].restarts, 1);
        assert!(!record_restart(&mut pods, "missing"));
        assert_eq!(total_restarts(&pods), 17);
    }

    #[test]
    fn t5_count_by_namespace() {
        let counts = count_by_namespace(&sample());
        assert_eq!(counts.len(), 3);
        assert_eq!(counts.get("shop"), Some(&2));
        assert_eq!(counts.get("data"), Some(&1));
        assert_eq!(counts.get("kube-system"), Some(&1));
        assert_eq!(counts.get("missing"), None);
    }

    #[test]
    fn t6_selector() {
        let mut labels = HashMap::new();
        labels.insert(String::from("tier"), String::from("web"));
        labels.insert(String::from("app"), String::from("shop"));
        labels.insert(String::from("env"), String::from("prod"));
        assert_eq!(selector(&labels), "app=shop,env=prod,tier=web");
        assert_eq!(selector(&HashMap::new()), "");
    }
}
