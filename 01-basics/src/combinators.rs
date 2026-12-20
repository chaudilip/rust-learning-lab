//! Lesson: combinators on Option and Result, and more patterns
//! (match guards, ranges, `@`, `matches!`, `let`-`else`, `while let`).
//!
//!     cargo test -p basics combinators
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// --- Part A: Option combinators -----------------------------------------------
//
// A combinator is a method that takes a closure and works on the value
// INSIDE an Option or Result, without you writing a `match`.
// Each assert below shows what one does. Read them like a table.
fn option_tour() {
    let some: Option<i32> = Some(4);
    let none: Option<i32> = None;

    // map: change the value inside, if there is one. None stays None.
    assert_eq!(some.map(|n| n * 2), Some(8));
    assert_eq!(none.map(|n| n * 2), None);

    // filter: keep the value only if the test passes.
    assert_eq!(some.filter(|n| *n > 10), None);
    assert_eq!(some.filter(|n| *n > 1), Some(4));

    // and_then: like map, but the closure ITSELF returns an Option.
    // Use it for a second step that can also fail.
    // (With map you would get Option<Option<i32>> instead.)
    let half = |n: i32| if n % 2 == 0 { Some(n / 2) } else { None };
    assert_eq!(some.and_then(half), Some(2));
    assert_eq!(Some(3).and_then(half), None);

    // Getting the value out, with a fallback:
    assert_eq!(none.unwrap_or(0), 0); // a fixed value
    assert_eq!(none.unwrap_or_else(|| 2 + 2), 4); // computed only when needed
    assert_eq!(none.unwrap_or_default(), 0); // the type's Default (0, "", ...)

    // Asking a question about the value:
    assert!(some.is_some_and(|n| n > 3));
    assert!(!none.is_some_and(|n| n > 3));

    // `_or` vs `_or_else`: the argument of `unwrap_or(x)` is ALWAYS built,
    // even when it is not used. `unwrap_or_else(|| x)` only runs the closure
    // on None. Prefer `_or_else` when the fallback does work, like format!.
}

// --- Part B: Result combinators -----------------------------------------------
fn result_tour() {
    let good: Result<i32, String> = Ok(3);
    let bad: Result<i32, String> = Err(String::from("boom"));

    // map: change the Ok value. An Err passes through untouched.
    assert_eq!(good.clone().map(|n| n + 1), Ok(4));
    assert_eq!(bad.clone().map(|n| n + 1), Err(String::from("boom")));

    // map_err: change the Err value. An Ok passes through untouched.
    // This is how you turn someone else's error into yours.
    assert_eq!(bad.clone().map_err(|e| e.len()), Err(4));

    // and_then: a next step that can also fail.
    let check = |n: i32| {
        if n > 5 {
            Ok(n)
        } else {
            Err(format!("{n} too small"))
        }
    };
    assert_eq!(
        good.clone().and_then(check),
        Err(String::from("3 too small"))
    );

    // ok(): Result -> Option, throwing the error away.
    assert_eq!(good.clone().ok(), Some(3));
    assert_eq!(bad.clone().ok(), None);

    // ok_or / ok_or_else: Option -> Result, supplying the error.
    assert_eq!(Some(1).ok_or("missing"), Ok(1));
    assert_eq!(None::<i32>.ok_or("missing"), Err("missing"));
}

// Chaining them. Read top to bottom: find, convert, parse, scale.
// Every step that can fail produces an Err that skips the rest.
fn timeout_ms(config: &HashMap<String, String>) -> Result<u64, String> {
    config
        .get("timeout") //                               Option<&String>
        .ok_or_else(|| String::from("timeout not set")) // Result<&String, String>
        .and_then(|t| t.parse::<u64>().map_err(|e| format!("bad timeout: {e}")))
        .map(|secs| secs * 1000)
}

// --- Part C: more patterns ------------------------------------------------------

enum Message {
    Move { x: i32, y: i32 },
    Write(String),
    Quit,
}

// Arms are tried top to bottom; the first one that matches wins.
fn describe(msg: &Message) -> String {
    match msg {
        // literal values inside a pattern
        Message::Move { x: 0, y: 0 } => String::from("stay"),
        // mix literals and bindings
        Message::Move { x, y: 0 } => format!("horizontal {x}"),
        // a match GUARD: an extra `if` condition on the arm
        Message::Move { x, y } if x == y => format!("diagonal {x}"),
        Message::Move { x, y } => format!("move {x},{y}"),
        Message::Write(text) if text.is_empty() => String::from("empty"),
        Message::Write(text) => format!("write {text}"),
        Message::Quit => String::from("quit"),
    }
}

// Ranges in patterns, and `@` to keep the value that matched a range.
fn size(n: u32) -> String {
    match n {
        0 => String::from("none"),
        small @ 1..=9 => format!("small ({small})"),
        10..=99 => String::from("medium"),
        _ => String::from("large"),
    }
}

// matches!(value, pattern) is a short `match` that returns true or false.
// It also takes a guard.
fn is_horizontal_move(msg: &Message) -> bool {
    matches!(msg, Message::Move { y: 0, .. }) // `..` = ignore the other fields
}

// let-else: "this must match, otherwise leave now".
// The `else` block MUST leave the function (return, break, panic...).
// After it, the bound variables are usable with no extra nesting.
fn parse_point(s: &str) -> Result<(i32, i32), String> {
    let Some((left, right)) = s.split_once(',') else {
        return Err(format!("no comma in '{s}'"));
    };
    let Ok(x) = left.trim().parse::<i32>() else {
        return Err(format!("bad x: '{left}'"));
    };
    let Ok(y) = right.trim().parse::<i32>() else {
        return Err(format!("bad y: '{right}'"));
    };
    Ok((x, y))
}

// while let: keep looping as long as the pattern matches.
// `Vec::pop` returns Some(last item) until the Vec is empty, then None.
// In stage 4 the main loop of a Kubernetes watcher looks just like this:
//     while let Some(event) = stream.try_next().await? { ... }
fn reversed(mut items: Vec<i32>) -> Vec<i32> {
    let mut out = Vec::new();
    while let Some(item) = items.pop() {
        out.push(item);
    }
    out
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
enum Phase {
    Pending,
    Running,
    Succeeded,
    Failed { reason: String },
}

#[derive(Debug, PartialEq)]
struct Container {
    name: String,
    image: String,
}

#[derive(Debug, PartialEq)]
struct Pod {
    name: String,
    node: Option<String>, // None until the scheduler places the pod
    phase: Phase,
    containers: Vec<Container>,
    labels: HashMap<String, String>,
}

// 1. The node the pod runs on, or "<unscheduled>" if it has none.
//    No `match` or `if let`: use a combinator.
//    Hint: `pod.node.as_deref()` turns &Option<String> into Option<&str>,
//    which is easy to fall back from. Or try `.clone()` with
//    `unwrap_or_else`.
fn node_name(pod: &Pod) -> String {
    pod.node.as_deref().unwrap_or("<unscheduled>").to_string()
}

// 2. The tag of an image: the text after the LAST ':'.
//      "nginx:1.25"             -> Some("1.25")
//      "localhost:5000/app:v2"  -> Some("v2")
//      "nginx"                  -> None   (no ':')
//      "nginx:"                 -> None   (empty tag)
//    Hint: `rsplit_once(':')`, then `map` and `filter`.
fn image_tag(image: &str) -> Option<&str> {
    image
        .rsplit_once(":")
        .map(|(_, tag)| tag)
        .filter(|tag| !tag.is_empty())
}

// 3. The tag of the pod's FIRST container, or None.
//    None if there are no containers, or the first image has no tag.
//    Hint: `pod.containers.first()` returns an Option. Then `and_then`.
fn first_tag(pod: &Pod) -> Option<&str> {
    pod.containers.first().and_then(|c| image_tag(&c.image))
}

// 4. Parse a port number. On failure, the error message is
//      "bad port '<text>': <the ParseIntError's message>"
//    Use `map_err`, not `match`.
fn parse_port(s: &str) -> Result<u16, String> {
    s.parse::<u16>().map_err(|e| format!("bad port '{s}': {e}"))
}

// 5. Read the pod's "port" label and parse it.
//      no "port" label -> Err("no port label")
//      a bad number    -> the error from parse_port
//    One chain, like `timeout_ms` in the worked example.
fn port_label(pod: &Pod) -> Result<u16, String> {
    pod.labels
        .get("port")
        .ok_or_else(|| String::from("no port label"))
        .and_then(|s| parse_port(s))
}

// 6. Describe a restart count, using ONE `match`:
//      0       -> "healthy"
//      1 to 3  -> "flaky"
//      4 to 9  -> "unstable (n)"     e.g. "unstable (4)"
//      10+     -> "crash loop (n)"   e.g. "crash loop (10)"
//    Use ranges, and either `@` or a match guard (or both).
fn restart_status(restarts: u32) -> String {
    match restarts {
        0 => String::from("healthy"),
        1..=3 => String::from("flaky"),
        4..=9 => format!("unstable ({restarts})"),
        _ => format!("crash loop ({restarts})"),
    }
}

// 7. True only for a pod that Failed with the reason "OOMKilled"
//    (killed for using too much memory).
//    One line with `matches!` and a guard.
fn is_oom(phase: &Phase) -> bool {
    matches!(phase,Phase::Failed{reason} if reason == "OOMKilled")
}

// 8. A one-line summary, using `let`-`else` (no `match`, no `if let`):
//      no node       -> "web is not scheduled"
//      no containers -> "web has no containers"
//      otherwise     -> "web runs nginx:1.25 on node-a"  (first container)
//    Check the node first.
fn summary(pod: &Pod) -> String {
    let Some(node) = &pod.node else {
        return format!("{} is not scheduled", pod.name);
    };
    let Some(container) = pod.containers.first() else {
        return format!("{} has no containers", pod.name);
    };
    format!("{} runs {} on {}", pod.name, container.image, node)
}

// 9. Roll back a deployment. `steps` holds what was done, oldest first.
//    Undo steps from the NEWEST backwards, producing "undo <step>" for each.
//    Stop when you reach a step called "checkpoint": remove it from `steps`
//    but don't undo it, and leave the older steps in place.
//      steps before: ["create ns", "checkpoint", "deploy web", "scale web"]
//      returns:      ["undo scale web", "undo deploy web"]
//      steps after:  ["create ns"]
//    Hint: `while let` with `steps.pop()`, and `break`.
fn rollback(steps: &mut Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    while let Some(item) = steps.pop() {
        if item == "checkpoint" {
            break;
        }
        out.push(format!("undo {item}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod(node: Option<&str>, images: &[&str], labels: &[(&str, &str)]) -> Pod {
        Pod {
            name: String::from("web"),
            node: node.map(|n| n.to_string()),
            phase: Phase::Running,
            containers: images
                .iter()
                .enumerate()
                .map(|(i, image)| Container {
                    name: format!("c{i}"),
                    image: image.to_string(),
                })
                .collect(),
            labels: labels
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    #[test]
    fn t0_worked_example() {
        option_tour();
        result_tour();

        let mut config = HashMap::new();
        assert_eq!(timeout_ms(&config), Err(String::from("timeout not set")));
        config.insert(String::from("timeout"), String::from("5"));
        assert_eq!(timeout_ms(&config), Ok(5000));
        config.insert(String::from("timeout"), String::from("soon"));
        assert_eq!(
            timeout_ms(&config),
            Err(String::from("bad timeout: invalid digit found in string"))
        );

        assert_eq!(describe(&Message::Move { x: 0, y: 0 }), "stay");
        assert_eq!(describe(&Message::Move { x: 5, y: 0 }), "horizontal 5");
        assert_eq!(describe(&Message::Move { x: 2, y: 2 }), "diagonal 2");
        assert_eq!(describe(&Message::Move { x: 1, y: 2 }), "move 1,2");
        assert_eq!(describe(&Message::Write(String::new())), "empty");
        assert_eq!(describe(&Message::Quit), "quit");

        assert_eq!(size(0), "none");
        assert_eq!(size(7), "small (7)");
        assert_eq!(size(500), "large");

        assert!(is_horizontal_move(&Message::Move { x: 3, y: 0 }));
        assert!(!is_horizontal_move(&Message::Quit));

        assert_eq!(parse_point("3, 4"), Ok((3, 4)));
        assert_eq!(parse_point("3 4"), Err(String::from("no comma in '3 4'")));
        assert_eq!(parse_point("a,4"), Err(String::from("bad x: 'a'")));

        assert_eq!(reversed(vec![1, 2, 3]), vec![3, 2, 1]);
    }

    #[test]
    fn t1_node_name() {
        assert_eq!(node_name(&pod(Some("node-a"), &[], &[])), "node-a");
        assert_eq!(node_name(&pod(None, &[], &[])), "<unscheduled>");
    }

    #[test]
    fn t2_image_tag() {
        assert_eq!(image_tag("nginx:1.25"), Some("1.25"));
        assert_eq!(image_tag("localhost:5000/app:v2"), Some("v2"));
        assert_eq!(image_tag("nginx"), None);
        assert_eq!(image_tag("nginx:"), None);
    }

    #[test]
    fn t3_first_tag() {
        assert_eq!(
            first_tag(&pod(None, &["nginx:1.25", "sidecar"], &[])),
            Some("1.25")
        );
        assert_eq!(first_tag(&pod(None, &["sidecar", "nginx:1.25"], &[])), None);
        assert_eq!(first_tag(&pod(None, &[], &[])), None);
    }

    #[test]
    fn t4_parse_port() {
        assert_eq!(parse_port("8080"), Ok(8080));
        assert_eq!(
            parse_port("abc"),
            Err(String::from(
                "bad port 'abc': invalid digit found in string"
            ))
        );
        assert_eq!(
            parse_port("70000"),
            Err(String::from(
                "bad port '70000': number too large to fit in target type"
            ))
        );
    }

    #[test]
    fn t5_port_label() {
        assert_eq!(port_label(&pod(None, &[], &[("port", "8080")])), Ok(8080));
        assert_eq!(
            port_label(&pod(None, &[], &[("app", "web")])),
            Err(String::from("no port label"))
        );
        assert_eq!(
            port_label(&pod(None, &[], &[("port", "abc")])),
            Err(String::from(
                "bad port 'abc': invalid digit found in string"
            ))
        );
    }

    #[test]
    fn t6_restart_status() {
        assert_eq!(restart_status(0), "healthy");
        assert_eq!(restart_status(1), "flaky");
        assert_eq!(restart_status(3), "flaky");
        assert_eq!(restart_status(4), "unstable (4)");
        assert_eq!(restart_status(9), "unstable (9)");
        assert_eq!(restart_status(10), "crash loop (10)");
        assert_eq!(restart_status(250), "crash loop (250)");
    }

    #[test]
    fn t7_is_oom() {
        let oom = Phase::Failed {
            reason: String::from("OOMKilled"),
        };
        let error = Phase::Failed {
            reason: String::from("Error"),
        };
        assert!(is_oom(&oom));
        assert!(!is_oom(&error));
        assert!(!is_oom(&Phase::Running));
    }

    #[test]
    fn t8_summary() {
        assert_eq!(
            summary(&pod(Some("node-a"), &["nginx:1.25", "sidecar"], &[])),
            "web runs nginx:1.25 on node-a"
        );
        assert_eq!(
            summary(&pod(None, &["nginx:1.25"], &[])),
            "web is not scheduled"
        );
        assert_eq!(summary(&pod(None, &[], &[])), "web is not scheduled");
        assert_eq!(
            summary(&pod(Some("node-a"), &[], &[])),
            "web has no containers"
        );
    }

    #[test]
    fn t9_rollback() {
        let mut steps: Vec<String> = ["create ns", "checkpoint", "deploy web", "scale web"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            rollback(&mut steps),
            vec!["undo scale web", "undo deploy web"]
        );
        assert_eq!(steps, vec!["create ns"]);

        let mut no_checkpoint = vec![String::from("a"), String::from("b")];
        assert_eq!(rollback(&mut no_checkpoint), vec!["undo b", "undo a"]);
        assert!(no_checkpoint.is_empty());

        let mut empty: Vec<String> = Vec::new();
        assert_eq!(rollback(&mut empty), Vec::<String>::new());
    }
}
