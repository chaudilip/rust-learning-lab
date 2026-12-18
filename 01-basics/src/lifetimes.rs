//! Lesson: lifetimes.
//!
//!     cargo test -p basics lifetimes
//!
//! This lesson works a little differently. Four of the exercises are inside
//! `/* ... */` comment blocks, because they do not compile as written.
//! For each one: delete the `/*` line and the `*/` line, read the compiler
//! error, and fix the code. Do them one at a time.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// Every reference has a LIFETIME: the stretch of code where it is valid.
// A reference must never outlive the data it points to. The compiler
// checks this for you, and nearly always works the lifetimes out itself.
//
// One input reference, one output reference: nothing to write.
// The result can only have come from `text`, so the compiler knows.
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

// TWO input references and a returned reference: now the compiler cannot
// tell which input the result borrows from, so you must say.
//
// `<'a>` declares a lifetime name (like `<T>` declares a type name).
// Putting `'a` on both inputs and the output says:
//   "the result is valid only while BOTH a and b are still alive."
//
// The annotation does not change how long anything lives. It only
// DESCRIBES the relationship, so the compiler can check the callers.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// When the result only ever comes from ONE of the inputs, tie it to just
// that one. `prefix` gets no `'a`: it may die as soon as the call is over.
fn skip_prefix<'a>(text: &'a str, prefix: &str) -> &'a str {
    if text.starts_with(prefix) {
        &text[prefix.len()..]
    } else {
        text
    }
}

// A struct that HOLDS a reference needs a lifetime too:
// "an Excerpt must not outlive the text it points into."
#[derive(Debug, PartialEq)]
struct Excerpt<'a> {
    text: &'a str,
}

// `impl<'a>` declares it again for the impl block, like `impl<T>`.
impl<'a> Excerpt<'a> {
    // Borrow the part of `source` before the first full stop.
    fn first_sentence(source: &'a str) -> Excerpt<'a> {
        let end = source.find('.').unwrap_or(source.len());
        Excerpt {
            text: &source[..end],
        }
    }

    // `&self` in, reference out: the compiler assumes the result borrows
    // from self. No annotation needed.
    fn text(&self) -> &str {
        self.text
    }
}

// `'static` is the one built-in lifetime: valid for the whole program.
// String literals are `&'static str`, because they are baked into the binary.
fn greeting(formal: bool) -> &'static str {
    if formal { "Good morning" } else { "hey" }
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

// 1. Return `value`, unless it is empty: then return `fallback`.
//    Remove the comment markers, read the error, add lifetimes.

fn default_if_empty<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.is_empty() {
        return fallback;
    }
    value
}

#[test]
fn t1_default_if_empty() {
    assert_eq!(default_if_empty("shop", "default"), "shop");
    assert_eq!(default_if_empty("", "default"), "default");
}

// 2. A pod reference looks like "namespace/name". Return the namespace part.
//    If there is no '/', return the whole text.
//      "shop/web-1" -> "shop"       "web-1" -> "web-1"
//    The `cluster` argument is not used in the body (pretend it is there
//    for logging). The result never borrows from it, and the test checks
//    that: `cluster` is destroyed BEFORE the result is used. Annotate the
//    signature so that is allowed. Hint: `split_once('/')`.

fn namespace_of<'a>(pod_ref: &'a str, cluster: &str) -> &'a str {
    if let Some((namespace, name)) = pod_ref.split_once("/") {
        return namespace;
    }
    pod_ref
}

#[test]
fn t2_namespace_of() {
    let pod_ref = String::from("shop/web-1");
    let namespace;
    {
        let cluster = String::from("prod-eu");
        namespace = namespace_of(&pod_ref, &cluster);
    } // `cluster` is dropped here
    assert_eq!(namespace, "shop");
    assert_eq!(namespace_of("web-1", "prod-eu"), "web-1");
}

// 3. A struct that borrows both of its fields from one piece of text.
//    Add the lifetime to the struct, the impl, and `parse`, then write
//    the two bodies.
//      parse("shop/web-1") -> Some(PodRef { namespace: "shop", name: "web-1" })
//      parse("web-1")      -> None
//      full()              -> "shop/web-1"   (a new String)

#[derive(Debug, PartialEq)]
struct PodRef<'a> {
    namespace: &'a str,
    name: &'a str,
}

impl<'a> PodRef<'a> {
    fn parse(text: &'a str) -> Option<PodRef> {
        if let Some((namespace, name)) = text.split_once("/") {
            return Some(PodRef { namespace, name });
        }
        None
    }

    fn full(&self) -> String {
        format!("{}/{}", self.namespace, self.name)
    }
}

#[test]
fn t3_pod_ref() {
    let text = String::from("shop/web-1");
    let parsed = PodRef::parse(&text);
    assert_eq!(
        parsed,
        Some(PodRef {
            namespace: "shop",
            name: "web-1"
        })
    );
    assert_eq!(PodRef::parse("web-1"), None);
    assert_eq!(parsed.unwrap().full(), "shop/web-1");
}

// 4. No annotations needed here: work out why from the worked example.
//    Return the longest name, or None if there are no names.
//    If two tie, return the first.
struct Registry {
    names: Vec<String>,
}

impl Registry {
    fn longest_name(&self) -> Option<&str> {
        let mut longer_name: Option<&str> = None;
        for name in &self.names {
            if longer_name.is_none_or(|l| name.len() > l.len()) {
                longer_name = Some(name.as_str())
            }
        }
        longer_name
    }
}

// 5. This one CANNOT be fixed by adding lifetimes. Uncomment it, read the
//    error, and work out why. Then change the function so it compiles and
//    the test passes. (You may change the return type.)

fn make_label(name: &str) -> String {
    let label = format!("app={name}");
    label
}

#[test]
fn t5_make_label() {
    assert_eq!(make_label("web"), "app=web");
}

// 6. Return the phase as text: "Running" or "Pending".
//    Why is `'static` correct here?
fn phase_text(running: bool) -> &'static str {
    if running { "Running" } else { "Pending" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t0_worked_example() {
        assert_eq!(first_word("hello big world"), "hello");
        assert_eq!(longest("pod", "service"), "service");
        assert_eq!(skip_prefix("kube-system", "kube-"), "system");
        let source = String::from("Pods run containers. Services expose them.");
        let excerpt = Excerpt::first_sentence(&source);
        assert_eq!(excerpt.text(), "Pods run containers");
        assert_eq!(greeting(false), "hey");
    }

    #[test]
    fn t4_longest_name() {
        let registry = Registry {
            names: vec![
                String::from("web"),
                String::from("database"),
                String::from("cache"),
                String::from("frontend"),
            ],
        };
        assert_eq!(registry.longest_name(), Some("database"));
        let empty = Registry { names: vec![] };
        assert_eq!(empty.longest_name(), None);
    }

    #[test]
    fn t6_phase_text() {
        assert_eq!(phase_text(true), "Running");
        assert_eq!(phase_text(false), "Pending");
    }
}
