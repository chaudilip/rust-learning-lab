//! Lesson: enums, `match`, and `Option`.
//!
//!     cargo test -p basics enums
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// An enum is a type that is exactly ONE of several variants.
// Variants can be plain, or carry data (each variant can carry different data).
#[derive(Debug, PartialEq)]
enum Shape {
    Circle(f64),                      // carries one unnamed value
    Rect { width: f64, height: f64 }, // carries named fields, like a struct
    Empty,                            // carries nothing
}

// `match` must handle EVERY variant, or the code will not compile.
// Each arm can pull the data out of the variant.
fn shape_area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => 3.14 * radius * radius,
        Shape::Rect { width, height } => width * height,
        Shape::Empty => 0.0,
    }
}

// `Option<T>` is just an enum from the standard library:
//
//     enum Option<T> { Some(T), None }
//
// Rust has no null. "Maybe there is a value" is always an Option,
// and you must deal with the None case before you can use the value.
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn describe_first_even(numbers: &[i32]) -> String {
    match first_even(numbers) {
        Some(n) => format!("found {n}"),
        None => String::from("no even number"),
    }
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

// The lifecycle phase of a Kubernetes pod.
#[derive(Debug, PartialEq)]
enum PodPhase {
    Pending,
    Running,
    Succeeded,
    Failed,
}

impl PodPhase {
    // 1. A pod is finished when it has Succeeded or Failed.
    //    Use `match`. Hint: `A | B => ...` matches either variant.
    fn is_finished(&self) -> bool {
        match self {
            PodPhase::Succeeded | PodPhase::Failed => true,
            PodPhase::Pending | PodPhase::Running => false,
        }
    }

    // 2. Parse a phase from text: "Pending", "Running", "Succeeded", "Failed".
    //    Anything else returns None. Hint: you can `match` on a &str,
    //    and `_ => ...` is the catch-all arm.
    fn parse(s: &str) -> Option<PodPhase> {
        match s {
            "Pending" => Some(PodPhase::Pending),
            "Running" => Some(PodPhase::Running),
            "Succeeded" => Some(PodPhase::Succeeded),
            "Failed" => Some(PodPhase::Failed),
            _ => None,
        }
    }
}

// Things that can happen to a deployment.
#[derive(Debug, PartialEq)]
enum Event {
    Created(String), // deployment name
    Deleted(String), // deployment name
    Scaled { name: String, replicas: u32 },
}

// 3. Describe an event:
//      Created("web")                      -> "created web"
//      Deleted("web")                      -> "deleted web"
//      Scaled { name: "web", replicas: 3 } -> "scaled web to 3"
fn describe(event: &Event) -> String {
    match event {
        Event::Created(name) => format!("created {name}"),
        Event::Deleted(name) => format!("deleted {name}"),
        Event::Scaled { name, replicas } => format!("scaled {name} to {replicas}"),
    }
}

// 4. Return the well-known port for a service name:
//      "http" -> 80, "https" -> 443, "ssh" -> 22, anything else -> None
fn well_known_port(service: &str) -> Option<u16> {
    match service {
        "http" => Some(80),
        "https" => Some(443),
        "ssh" => Some(22),
        _ => None,
    }
}

// 5. Use `well_known_port`. If there is no known port, fall back to 8080.
//    First write it with `match`. Then look up `unwrap_or` on Option
//    and see how short it gets.
fn port_or_default(service: &str) -> u16 {
    well_known_port(service).unwrap_or(8080)
}

// 6. Is this text a phase that is finished?
//      "Failed" -> true, "Running" -> false, "nonsense" -> false
//    Combine `PodPhase::parse` and `is_finished`.
fn is_finished_text(s: &str) -> bool {
    match PodPhase::parse(s) {
        Some(phase) => PodPhase::is_finished(&phase),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t0_worked_example() {
        assert_eq!(
            shape_area(&Shape::Rect {
                width: 2.0,
                height: 3.0
            }),
            6.0
        );
        assert_eq!(shape_area(&Shape::Empty), 0.0);
        assert_eq!(describe_first_even(&[1, 3, 4]), "found 4");
        assert_eq!(describe_first_even(&[1, 3]), "no even number");
    }

    #[test]
    fn t1_is_finished() {
        assert!(!PodPhase::Pending.is_finished());
        assert!(!PodPhase::Running.is_finished());
        assert!(PodPhase::Succeeded.is_finished());
        assert!(PodPhase::Failed.is_finished());
    }

    #[test]
    fn t2_parse() {
        assert_eq!(PodPhase::parse("Running"), Some(PodPhase::Running));
        assert_eq!(PodPhase::parse("Failed"), Some(PodPhase::Failed));
        assert_eq!(PodPhase::parse("running"), None);
        assert_eq!(PodPhase::parse(""), None);
    }

    #[test]
    fn t3_describe() {
        assert_eq!(
            describe(&Event::Created(String::from("web"))),
            "created web"
        );
        assert_eq!(describe(&Event::Deleted(String::from("db"))), "deleted db");
        let scaled = Event::Scaled {
            name: String::from("web"),
            replicas: 3,
        };
        assert_eq!(describe(&scaled), "scaled web to 3");
    }

    #[test]
    fn t4_well_known_port() {
        assert_eq!(well_known_port("http"), Some(80));
        assert_eq!(well_known_port("https"), Some(443));
        assert_eq!(well_known_port("ssh"), Some(22));
        assert_eq!(well_known_port("gopher"), None);
    }

    #[test]
    fn t5_port_or_default() {
        assert_eq!(port_or_default("https"), 443);
        assert_eq!(port_or_default("my-app"), 8080);
    }

    #[test]
    fn t6_is_finished_text() {
        assert!(is_finished_text("Failed"));
        assert!(is_finished_text("Succeeded"));
        assert!(!is_finished_text("Running"));
        assert!(!is_finished_text("nonsense"));
    }
}
