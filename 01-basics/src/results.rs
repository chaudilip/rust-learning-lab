//! Lesson: `Result` and the `?` operator.
//!
//!     cargo test -p basics results
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// `Result<T, E>` is another enum from the standard library:
//
//     enum Result<T, E> { Ok(T), Err(E) }
//
// Option says "a value or nothing". Result says "a value or the reason it failed".
// Rust has no exceptions: a function that can fail returns a Result.

// Returning Ok or Err yourself.
fn check_adult(age: u8) -> Result<u8, String> {
    if age >= 18 {
        Ok(age)
    } else {
        Err(format!("too young: {age}"))
    }
}

// Calling something that returns a Result, and handling it with `match`.
// `s.parse::<u8>()` returns Result<u8, ParseIntError>. We turn its error
// into our own error type (here a String).
fn parse_age(s: &str) -> Result<u8, String> {
    match s.parse::<u8>() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("not an age: {s}")),
    }
}

// The `?` operator. `expr?` means:
//   - if it is Ok(value): unwrap it and carry on with `value`
//   - if it is Err(e):    return Err(e) from this function right now
// It only works inside a function that itself returns a Result
// with the same error type.
fn parse_adult(s: &str) -> Result<u8, String> {
    let age = parse_age(s)?;
    let age = check_adult(age)?;
    Ok(age)
}

// The same function without `?`, to show what it saves you:
fn parse_adult_long(s: &str) -> Result<u8, String> {
    let age = match parse_age(s) {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    match check_adult(age) {
        Ok(n) => Ok(n),
        Err(e) => Err(e),
    }
}

// Turning an Option into a Result: `ok_or(error)`.
//   Some(v) -> Ok(v)      None -> Err(error)
fn first_word(s: &str) -> Result<&str, String> {
    s.split_whitespace()
        .next()
        .ok_or(String::from("empty input"))
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

// 1. Divide a by b. If b is 0, return Err with the text "division by zero".
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// A real error type is usually an enum, not a String: the caller can
// `match` on exactly what went wrong.
#[derive(Debug, PartialEq)]
enum ConfigError {
    MissingEquals,         // the line had no '='
    InvalidNumber(String), // the text that failed to parse
    OutOfRange(u32),       // the number that was out of range
}

// 2. Parse `s` as a u32. On failure return ConfigError::InvalidNumber
//    carrying the original text. Hint: `s.parse::<u32>()`, then `match`.
fn parse_number(s: &str) -> Result<u32, ConfigError> {
    match s.parse::<u32>() {
        Ok(p) => Ok(p),
        Err(e) => Err(ConfigError::InvalidNumber(s.to_string())),
    }
}

// 3. Replicas must be between 1 and 10 inclusive.
//    Otherwise return ConfigError::OutOfRange carrying the number.
fn validate_replicas(n: u32) -> Result<u32, ConfigError> {
    if !(1..=10).contains(&n) {
        return Err(ConfigError::OutOfRange(n));
    }
    Ok(n)
}

// 4. Combine 2 and 3 using `?`: parse the text, then validate it.
//      "3" -> Ok(3), "abc" -> Err(InvalidNumber("abc")), "50" -> Err(OutOfRange(50))
fn parse_replicas(s: &str) -> Result<u32, ConfigError> {
    let age = parse_number(s)?;
    let age = validate_replicas(age)?;
    Ok(age)
}

// 5. Parse a line like "web=3" into the name and the replica count.
//      "web=3"   -> Ok(("web", 3))
//      "web"     -> Err(MissingEquals)
//      "web=abc" -> Err(InvalidNumber("abc"))
//      "web=0"   -> Err(OutOfRange(0))
//    Hint: `line.split_once('=')` returns Option<(&str, &str)>.
//    Turn that Option into a Result with `ok_or`, then use `?`.
//    You can unpack a tuple with: `let (name, value) = ...;`
fn parse_line(line: &str) -> Result<(&str, u32), ConfigError> {
    let (name, value) = line.split_once("=").ok_or(ConfigError::MissingEquals)?;
    let age = parse_replicas(value)?;
    Ok((name, age))
}

// 6. Add up the replicas of every line. Stop at the first bad line
//    and return its error. Hint: a `for` loop with `?` inside it.
fn total_replicas(lines: &[&str]) -> Result<u32, ConfigError> {
    let mut total = 0;
    for line in lines {
        let (_name, age) = parse_line(line)?;
        total += age
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t0_worked_example() {
        assert_eq!(parse_adult("42"), Ok(42));
        assert_eq!(parse_adult("abc"), Err(String::from("not an age: abc")));
        assert_eq!(parse_adult("7"), Err(String::from("too young: 7")));
        assert_eq!(parse_adult_long("7"), parse_adult("7"));
        assert_eq!(first_word("hello world"), Ok("hello"));
        assert_eq!(first_word("   "), Err(String::from("empty input")));
    }

    #[test]
    fn t1_divide() {
        assert_eq!(divide(10, 2), Ok(5));
        assert_eq!(divide(1, 0), Err(String::from("division by zero")));
    }

    #[test]
    fn t2_parse_number() {
        assert_eq!(parse_number("12"), Ok(12));
        assert_eq!(
            parse_number("abc"),
            Err(ConfigError::InvalidNumber(String::from("abc")))
        );
        assert_eq!(
            parse_number("-1"),
            Err(ConfigError::InvalidNumber(String::from("-1")))
        );
    }

    #[test]
    fn t3_validate_replicas() {
        assert_eq!(validate_replicas(1), Ok(1));
        assert_eq!(validate_replicas(10), Ok(10));
        assert_eq!(validate_replicas(0), Err(ConfigError::OutOfRange(0)));
        assert_eq!(validate_replicas(11), Err(ConfigError::OutOfRange(11)));
    }

    #[test]
    fn t4_parse_replicas() {
        assert_eq!(parse_replicas("3"), Ok(3));
        assert_eq!(
            parse_replicas("abc"),
            Err(ConfigError::InvalidNumber(String::from("abc")))
        );
        assert_eq!(parse_replicas("50"), Err(ConfigError::OutOfRange(50)));
    }

    #[test]
    fn t5_parse_line() {
        assert_eq!(parse_line("web=3"), Ok(("web", 3)));
        assert_eq!(parse_line("web"), Err(ConfigError::MissingEquals));
        assert_eq!(
            parse_line("web=abc"),
            Err(ConfigError::InvalidNumber(String::from("abc")))
        );
        assert_eq!(parse_line("web=0"), Err(ConfigError::OutOfRange(0)));
    }

    #[test]
    fn t6_total_replicas() {
        assert_eq!(total_replicas(&["web=3", "db=1", "cache=2"]), Ok(6));
        assert_eq!(total_replicas(&[]), Ok(0));
        assert_eq!(
            total_replicas(&["web=3", "db", "cache=99"]),
            Err(ConfigError::MissingEquals)
        );
    }
}
