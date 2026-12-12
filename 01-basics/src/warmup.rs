//! Warm-up: a review of what you already covered (ownership, borrowing,
//! slices, structs, methods). Replace each `todo!()` and run:
//!
//!     cargo test warmup
//!
//! Don't look anything up at first. Let the compiler errors guide you.
#![allow(dead_code)]

// 1. Borrowing: return the length of the longest word in `s`.
//    "hello big world" -> 5. An empty string -> 0.
fn longest_word_len(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut max_size: usize = 0;
    let mut start = 0;

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            max_size = max_size.max(i - start);
            start = i + 1
        }
    }

    max_size = max_size.max(bytes.len() - start);

    max_size
}

// 2. Slices: return the last word of `s` as a slice of the input (no new String).
//    "hello big world" -> "world". A string with no spaces returns itself.
fn last_word(s: &str) -> &str {
    let s = s.trim_end();
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate().rev() {
        if item == b' ' {
            return &s[i + 1..];
        }
    }

    &s[..]
}

// 3. Mutable borrow: append "!" to the string in place.
fn shout(s: &mut String) {
    s.push_str("!")
}

// 4. Ownership: take two Strings and return one joined with a space.
//    ("hello", "rust") -> "hello rust"
fn join(a: String, b: String) -> String {
    format!("{a} {b}")
}

// 5. Structs and methods.
#[derive(Debug, PartialEq)]
struct Counter {
    name: String,
    count: u32,
}

impl Counter {
    // Associated function (no self): start at 0.
    fn new(name: &str) -> Counter {
        Counter {
            name: name.to_string(),
            count: 0,
        }
    }

    // Add 1 to count. Decide: `&self`, `&mut self`, or `self`?
    fn increment(&mut self) {
        self.count += 1;
    }

    // True if this counter has a higher count than `other`.
    fn is_ahead_of(&self, other: &Counter) -> bool {
        self.count > other.count
    }

    // Consume the counter and return a summary like "clicks: 3".
    fn into_summary(self) -> String {
        format!("{}: {}", self.name, self.count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t1_longest_word_len() {
        assert_eq!(longest_word_len("hello big world"), 5);
        assert_eq!(longest_word_len("a kubernetes pod"), 10);
        assert_eq!(longest_word_len(""), 0);
    }

    #[test]
    fn t2_last_word() {
        assert_eq!(last_word("hello big world"), "world");
        assert_eq!(last_word("single"), "single");
    }

    #[test]
    fn t3_shout() {
        let mut s = String::from("hello");
        shout(&mut s);
        assert_eq!(s, "hello!");
    }

    #[test]
    fn t4_join() {
        let joined = join(String::from("hello"), String::from("rust"));
        assert_eq!(joined, "hello rust");
    }

    #[test]
    fn t5_counter() {
        let mut clicks = Counter::new("clicks");
        let views = Counter::new("views");
        assert_eq!(clicks.count, 0);

        clicks.increment();
        clicks.increment();
        clicks.increment();

        assert!(clicks.is_ahead_of(&views));
        assert!(!views.is_ahead_of(&clicks));
        assert_eq!(clicks.into_summary(), "clicks: 3");
    }
}
