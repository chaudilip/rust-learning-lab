//! Lesson: trait objects (`dyn Trait`, `Box`), `From`/`Into`, and the
//! `Error` trait.
//!
//!     cargo test -p basics trait_objects
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// --- Part A: trait objects ---------------------------------------------------

trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Square {
    side: f64,
}

impl Shape for Circle {
    fn name(&self) -> String {
        String::from("circle")
    }
    fn area(&self) -> f64 {
        3.14 * self.radius * self.radius
    }
}

impl Shape for Square {
    fn name(&self) -> String {
        String::from("square")
    }
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

// You already know `impl Trait`. The compiler picks ONE concrete type at
// compile time and writes a separate copy of the function for it.
fn describe(shape: &impl Shape) -> String {
    format!("{} with area {:.1}", shape.name(), shape.area())
}

// But what about a list holding a Circle AND a Square?
// A Vec holds values of ONE type, all the same size, and Circle and Square
// are different types. `Vec<impl Shape>` cannot work.
//
// `dyn Shape` means "some type that implements Shape, found out at RUN time".
// Its size is unknown, so it always lives behind a pointer:
//   - `Box<dyn Shape>`: an OWNED value on the heap (Box = owning pointer)
//   - `&dyn Shape`:     a BORROWED one
fn shapes() -> Vec<Box<dyn Shape>> {
    vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Square { side: 2.0 }),
    ]
}

// Calling a method on a `dyn Shape` looks up the right `area` at run time.
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn shape_name(shape: &dyn Shape) -> String {
    shape.name()
}

// Rule of thumb:
//   `impl Trait`: one type per call, slightly faster. Use it by default.
//   `dyn Trait`:  many different types mixed together. Use it when you must.

// --- Part B: From and Into ---------------------------------------------------

struct Feet(f64);
struct Meters(f64);

// `From` says how to build one type out of another.
impl From<Feet> for Meters {
    fn from(feet: Feet) -> Meters {
        Meters(feet.0 * 0.3048)
    }
}

// Implementing `From<A> for B` gives you `Into<B> for A` for free.
// Both lines below do the same thing.
fn ten_feet_in_meters() -> f64 {
    let a = Meters::from(Feet(10.0));
    let b: Meters = Feet(10.0).into(); // Rust needs the type annotation here
    assert_eq!(a.0, b.0);
    b.0
}

// `impl Into<String>` accepts anything that can become a String:
// a &str, a String, and so on. The caller no longer writes `.to_string()`.
fn greeting(name: impl Into<String>) -> String {
    let name: String = name.into();
    format!("hi {name}")
}

// --- Part C: real error types -----------------------------------------------

// A proper error type does three things:
//   1. derives Debug
//   2. implements Display, the message a human reads
//   3. implements std::error::Error, the marker "this is an error"
#[derive(Debug, PartialEq)]
enum AgeError {
    NotANumber(ParseIntError), // keeps the original error inside
    TooOld(u8),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber(e) => write!(f, "not a number: {e}"),
            AgeError::TooOld(age) => write!(f, "too old: {age}"),
        }
    }
}

// Error's methods all have defaults, so an empty block is enough.
impl Error for AgeError {}

// The secret behind `?`: on an Err, `?` calls `From::from` on the error.
// So if this impl exists, `?` turns a ParseIntError into an AgeError for us.
impl From<ParseIntError> for AgeError {
    fn from(e: ParseIntError) -> AgeError {
        AgeError::NotANumber(e)
    }
}

fn parse_age(s: &str) -> Result<u8, AgeError> {
    let age: u8 = s.parse()?; // ParseIntError -> AgeError, automatically
    if age > 150 {
        return Err(AgeError::TooOld(age));
    }
    Ok(age)
}

// `Box<dyn Error>` means "any error at all". Every type that implements
// Error converts into it, and so does a plain &str or String message.
// That is why `?` works on any error here.
fn older_of(a: &str, b: &str) -> Result<u8, Box<dyn Error>> {
    let a = parse_age(a)?; // AgeError -> Box<dyn Error>
    let b = parse_age(b)?;
    if a == b {
        return Err("same age".into()); // &str -> Box<dyn Error>
    }
    Ok(a.max(b))
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
struct Pod {
    name: String,
    namespace: String,
    restarts: u32,
    running: bool,
}

// A health check that a pod either passes or fails.
trait Check {
    fn name(&self) -> String;
    fn passes(&self, pod: &Pod) -> bool;
}

// The pod must be running.
struct IsRunning;

// The pod must have at most this many restarts.
struct MaxRestarts(u32);

// 1. Implement Check for both types.
//      IsRunning:      name "running",     passes if the pod is running
//      MaxRestarts(3): name "restarts<=3", passes if restarts <= 3
impl Check for IsRunning {
    fn name(&self) -> String {
        String::from("running")
    }

    fn passes(&self, pod: &Pod) -> bool {
        pod.running
    }
}

impl Check for MaxRestarts {
    fn name(&self) -> String {
        format!("restarts<={}", self.0)
    }

    fn passes(&self, pod: &Pod) -> bool {
        if pod.restarts <= self.0 {
            return true;
        }
        false
    }
}

// 2. Return the standard checks, in this order: IsRunning, then MaxRestarts(3).
//    Look at `shapes()` in the worked example.
fn default_checks() -> Vec<Box<dyn Check>> {
    vec![Box::new(IsRunning), Box::new(MaxRestarts(3))]
}

// 3. Run every check on the pod and return the NAMES of the checks that
//    FAILED, in order. An empty Vec means the pod is healthy.
//    Hint: an iterator chain with `filter` and `map`.
fn failed_checks(checks: &[Box<dyn Check>], pod: &Pod) -> Vec<String> {
    let failed: Vec<String> = checks
        .iter()
        .filter(|c| !c.passes(pod))
        .map(|c| c.name())
        .collect();
    failed
}

impl Pod {
    // 4. Build a new pod with 0 restarts that is running.
    //    `impl Into<String>` lets callers pass a &str OR a String.
    //    Look at `greeting` in the worked example.
    fn new(name: impl Into<String>, namespace: impl Into<String>) -> Pod {
        Pod {
            name: name.into(),
            namespace: namespace.into(),
            restarts: 0,
            running: true,
        }
    }
}

#[derive(Debug, PartialEq)]
enum ReplicaError {
    NotANumber(ParseIntError),
    TooMany(u32),
}

// 5. The messages a human reads:
//      NotANumber(e) -> "not a number: " followed by e's own message
//      TooMany(50)   -> "too many replicas: 50 (max 10)"
impl fmt::Display for ReplicaError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ReplicaError::NotANumber(e) => write!(f, "not a number: {e}"),
            ReplicaError::TooMany(n) => write!(f, "too many replicas: {n} (max 10)"),
        }
    }
}

// Already done for you, as in the worked example.
impl Error for ReplicaError {}

// 6. Wrap a ParseIntError in ReplicaError::NotANumber.
//    This is what lets `?` convert the error in exercise 7.
impl From<ParseIntError> for ReplicaError {
    fn from(e: ParseIntError) -> ReplicaError {
        ReplicaError::NotANumber(e)
    }
}

// 7. Parse the text as a u32 and allow at most 10 replicas.
//      "3" -> Ok(3)   "abc" -> Err(NotANumber(..))   "50" -> Err(TooMany(50))
//    Use `?` on the parse, with NO `match` and NO `map_err`. Your From impl
//    does the conversion.
fn parse_replicas(s: &str) -> Result<u32, ReplicaError> {
    let num = s.parse()?;
    if num > 10 {
        return Err(ReplicaError::TooMany(num));
    }
    Ok(num)
}

// 8. Add up lines like "web=3". The error type is `Box<dyn Error>`, so:
//      - a line with no '=' -> the message "missing '=' in: <line>"
//                              (build it with format!, then `.into()`)
//      - a bad number       -> the ReplicaError from parse_replicas,
//                              passed on with `?`
//    Hint: `split_once('=')` returns an Option. Look up `ok_or_else` to turn
//    it into a Result, or use a `match`.
fn sum_replicas(lines: &[&str]) -> Result<u32, Box<dyn Error>> {
    let mut total = 0;
    for line in lines {
        let (_name, count) = line
            .split_once("=")
            .ok_or_else(|| format!("missing '=' in: {line}"))?;
        total += parse_replicas(count)?;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod(restarts: u32, running: bool) -> Pod {
        Pod {
            name: String::from("web-1"),
            namespace: String::from("shop"),
            restarts,
            running,
        }
    }

    #[test]
    fn t0_worked_example() {
        assert_eq!(describe(&Square { side: 3.0 }), "square with area 9.0");
        assert_eq!(total_area(&shapes()), 3.14 + 4.0);
        assert_eq!(shape_name(&Circle { radius: 5.0 }), "circle");
        assert!((ten_feet_in_meters() - 3.048).abs() < 1e-9);
        assert_eq!(greeting("ada"), "hi ada");
        assert_eq!(greeting(String::from("bob")), "hi bob");
        assert_eq!(parse_age("42"), Ok(42));
        assert_eq!(parse_age("200"), Err(AgeError::TooOld(200)));
        assert!(matches!(parse_age("x"), Err(AgeError::NotANumber(_))));
        assert_eq!(older_of("30", "40").unwrap(), 40);
        assert_eq!(older_of("30", "30").unwrap_err().to_string(), "same age");
        assert_eq!(
            older_of("30", "200").unwrap_err().to_string(),
            "too old: 200"
        );
    }

    #[test]
    fn t1_checks() {
        assert_eq!(IsRunning.name(), "running");
        assert!(IsRunning.passes(&pod(0, true)));
        assert!(!IsRunning.passes(&pod(0, false)));

        assert_eq!(MaxRestarts(3).name(), "restarts<=3");
        assert!(MaxRestarts(3).passes(&pod(3, true)));
        assert!(!MaxRestarts(3).passes(&pod(4, true)));
    }

    #[test]
    fn t2_default_checks() {
        let names: Vec<String> = default_checks().iter().map(|c| c.name()).collect();
        assert_eq!(names, vec!["running", "restarts<=3"]);
    }

    // A check that only exists in the tests: it still fits in the same list.
    struct NotInDefault;
    impl Check for NotInDefault {
        fn name(&self) -> String {
            String::from("not-default")
        }
        fn passes(&self, pod: &Pod) -> bool {
            pod.namespace != "default"
        }
    }

    #[test]
    fn t3_failed_checks() {
        let checks = default_checks();
        assert_eq!(failed_checks(&checks, &pod(0, true)), Vec::<String>::new());
        assert_eq!(failed_checks(&checks, &pod(9, true)), vec!["restarts<=3"]);
        assert_eq!(
            failed_checks(&checks, &pod(9, false)),
            vec!["running", "restarts<=3"]
        );

        let mut more = default_checks();
        more.push(Box::new(NotInDefault));
        let mut p = pod(0, false);
        p.namespace = String::from("default");
        assert_eq!(failed_checks(&more, &p), vec!["running", "not-default"]);
    }

    #[test]
    fn t4_pod_new() {
        let expected = Pod {
            name: String::from("web-1"),
            namespace: String::from("shop"),
            restarts: 0,
            running: true,
        };
        assert_eq!(Pod::new("web-1", "shop"), expected);
        assert_eq!(Pod::new(String::from("web-1"), "shop"), expected);
    }

    #[test]
    fn t5_display() {
        assert_eq!(
            ReplicaError::TooMany(50).to_string(),
            "too many replicas: 50 (max 10)"
        );
        let e = "abc".parse::<u32>().unwrap_err();
        assert_eq!(
            ReplicaError::NotANumber(e).to_string(),
            "not a number: invalid digit found in string"
        );
    }

    #[test]
    fn t6_from() {
        let e = "abc".parse::<u32>().unwrap_err();
        assert_eq!(ReplicaError::from(e.clone()), ReplicaError::NotANumber(e));
    }

    #[test]
    fn t7_parse_replicas() {
        assert_eq!(parse_replicas("3"), Ok(3));
        assert_eq!(parse_replicas("10"), Ok(10));
        assert_eq!(parse_replicas("50"), Err(ReplicaError::TooMany(50)));
        let e = "abc".parse::<u32>().unwrap_err();
        assert_eq!(parse_replicas("abc"), Err(ReplicaError::NotANumber(e)));
    }

    #[test]
    fn t8_sum_replicas() {
        assert_eq!(sum_replicas(&["web=3", "db=2"]).unwrap(), 5);
        assert_eq!(sum_replicas(&[]).unwrap(), 0);
        assert_eq!(
            sum_replicas(&["web=3", "db"]).unwrap_err().to_string(),
            "missing '=' in: db"
        );
        assert_eq!(
            sum_replicas(&["web=50"]).unwrap_err().to_string(),
            "too many replicas: 50 (max 10)"
        );
        assert_eq!(
            sum_replicas(&["web=x"]).unwrap_err().to_string(),
            "not a number: invalid digit found in string"
        );
    }
}
