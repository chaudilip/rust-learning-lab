//! Lesson: generics.
//!
//!     cargo test -p basics generics
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

use std::fmt::Display;

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// A generic function works for many types. `<T>` declares a type
// parameter: a placeholder that the caller fills in.
// You have used generics all along: Vec<T>, Option<T>, Result<T, E>.
//
// This one works for a slice of ANY type, because it never looks
// inside the items.
fn count<T>(items: &[T]) -> usize {
    items.len()
}

// As soon as you DO something with a T, you must say what T can do.
// That is a trait bound: `T: PartialOrd + Copy` means
// "T can be compared with > and can be copied".
// Remove the bound and `item > best` will not compile.
fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    if items.is_empty() {
        return None;
    }
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

// These three functions mean exactly the same thing.
// `&impl Display` from the traits lesson was shorthand for a generic.
fn show_a(item: &impl Display) -> String {
    format!("<{item}>")
}

fn show_b<T: Display>(item: &T) -> String {
    format!("<{item}>")
}

fn show_c<T>(item: &T) -> String
where
    T: Display, // `where` is the same bound, written after the signature
{
    format!("<{item}>")
}

// A generic struct: one definition, usable with any type.
#[derive(Debug, PartialEq)]
struct Pair<T> {
    left: T,
    right: T,
}

// `impl<T>` declares T again for the impl block.
// These methods exist for every Pair<T>.
impl<T> Pair<T> {
    fn new(left: T, right: T) -> Self {
        Pair { left, right }
    }

    fn swap(self) -> Pair<T> {
        Pair {
            left: self.right,
            right: self.left,
        }
    }
}

// A bound on the impl block: this method only exists when T can be
// compared and copied. Pair<i32> has `max`, a Pair of some type
// without PartialOrd does not.
impl<T: PartialOrd + Copy> Pair<T> {
    fn max(&self) -> T {
        if self.left > self.right {
            self.left
        } else {
            self.right
        }
    }
}

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

// 1. Return a copy of the first item, or `fallback` if the slice is empty.
//    The body needs to copy an item out of a borrowed slice with `.clone()`,
//    so T needs a bound. The signature has it already: notice `T: Clone`.
fn first_or<T: Clone>(items: &[T], fallback: T) -> T {
    if items.is_empty() {
        return fallback;
    }
    items[0].clone()
}

// 2. Count how many items are equal to `target`.
//    This will NOT compile until you add a bound to T. Read the compiler
//    error: it tells you which trait `==` needs.
fn count_matching<T: PartialEq>(items: &[T], target: &T) -> usize {
    let mut count: usize = 0;
    for item in items {
        if target == item {
            count += 1
        }
    }
    count
}

// 3. One page of results from a list call. The Kubernetes API returns
//    lists like this: some items, plus a token if there are more pages.
#[derive(Debug, PartialEq)]
struct Page<T> {
    items: Vec<T>,
    continue_token: Option<String>,
}

impl<T> Page<T> {
    // A page with these items and no continue token.
    fn new(items: Vec<T>) -> Self {
        Page {
            items,
            continue_token: None,
        }
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    // The first item, or None if the page is empty.
    // Hint: Vec already has a method that returns exactly this.
    fn first(&self) -> Option<&T> {
        if self.items.is_empty() {
            return None;
        }
        Some(&self.items[0])
    }

    // True if there is a continue token.
    // Hint: Option has `.is_some()`.
    fn has_more(&self) -> bool {
        self.continue_token.is_some()
    }
}

// Types for the remaining exercises (already complete).
trait Named {
    fn name(&self) -> &str;
}

#[derive(Debug, PartialEq, Clone)]
struct Pod {
    name: String,
    restarts: u32,
}

#[derive(Debug, PartialEq, Clone)]
struct Service {
    name: String,
    port: u16,
}

impl Named for Pod {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Named for Service {
    fn name(&self) -> &str {
        &self.name
    }
}

// 4. Return the names of all items. Works for pods, services, or any
//    other type that implements Named.
//    Read the signature: `T: Named` is what lets you call `.name()` on
//    an item. Try deleting the bound afterwards to see the error.
fn names<T: Named>(items: &[T]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for item in items {
        names.push(item.name().to_string())
    }
    names
}

// 5. A method that only exists when the items are Named:
//    find the item with this name on the page.
impl<T: Named> Page<T> {
    fn find(&self, name: &str) -> Option<&T> {
        self.items.iter().find(|&item| item.name() == name)
    }
}

// 6. A tiny in-memory version of what kube-rs calls `Api<T>`:
//    one store type that works for pods, services, or anything Named.
#[derive(Debug, PartialEq)]
enum StoreError {
    AlreadyExists(String), // carries the name
    NotFound(String),      // carries the name
}

struct Store<T> {
    items: Vec<T>,
}

impl<T: Named + Clone> Store<T> {
    fn new() -> Self {
        Store { items: Vec::new() }
    }

    // Add an item. If one with the same name is already stored,
    // return AlreadyExists and do not add it.
    fn create(&mut self, item: T) -> Result<(), StoreError> {
        for existing in &self.items {
            if existing.name() == item.name() {
                return Err(StoreError::AlreadyExists(item.name().to_string()));
            }
        }
        self.items.push(item);
        Ok(())
    }

    // Return a clone of the item with this name, or NotFound.
    fn get(&self, name: &str) -> Result<T, StoreError> {
        for existing in &self.items {
            if existing.name() == name {
                return Ok(existing.clone());
            }
        }
        Err(StoreError::NotFound(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod(name: &str, restarts: u32) -> Pod {
        Pod {
            name: name.to_string(),
            restarts,
        }
    }

    fn service(name: &str, port: u16) -> Service {
        Service {
            name: name.to_string(),
            port,
        }
    }

    #[test]
    fn t0_worked_example() {
        assert_eq!(count(&["a", "b"]), 2);
        assert_eq!(largest(&[3, 9, 4]), Some(9));
        assert_eq!(largest(&[1.5, 0.2]), Some(1.5));
        assert_eq!(largest::<i32>(&[]), None);
        assert_eq!(show_a(&7), "<7>");
        assert_eq!(show_b(&"hi"), "<hi>");
        assert_eq!(show_c(&2.5), "<2.5>");
        assert_eq!(Pair::new(1, 2).swap(), Pair::new(2, 1));
        assert_eq!(Pair::new(4, 9).max(), 9);
    }

    #[test]
    fn t1_first_or() {
        assert_eq!(first_or(&[5, 6, 7], 0), 5);
        assert_eq!(first_or(&[], 42), 42);
        let words = [String::from("pod"), String::from("svc")];
        assert_eq!(first_or(&words, String::from("none")), "pod");
    }

    #[test]
    fn t2_count_matching() {
        assert_eq!(count_matching(&[1, 2, 1, 3, 1], &1), 3);
        assert_eq!(count_matching(&["a", "b"], &"z"), 0);
        let pods = [pod("web", 1), pod("db", 0), pod("web", 1)];
        assert_eq!(count_matching(&pods, &pod("web", 1)), 2);
    }

    #[test]
    fn t3_page() {
        let page = Page::new(vec![10, 20, 30]);
        assert_eq!(page.len(), 3);
        assert_eq!(page.first(), Some(&10));
        assert!(!page.has_more());

        let more = Page {
            items: vec!["a"],
            continue_token: Some(String::from("abc123")),
        };
        assert!(more.has_more());

        let empty: Page<u8> = Page::new(vec![]);
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.first(), None);
    }

    #[test]
    fn t4_names() {
        let pods = [pod("web-1", 0), pod("web-2", 3)];
        assert_eq!(names(&pods), vec!["web-1", "web-2"]);
        let services = [service("db", 5432)];
        assert_eq!(names(&services), vec!["db"]);
    }

    #[test]
    fn t5_find() {
        let page = Page::new(vec![service("web", 80), service("db", 5432)]);
        assert_eq!(page.find("db"), Some(&service("db", 5432)));
        assert_eq!(page.find("cache"), None);
    }

    #[test]
    fn t6_store() {
        let mut pods = Store::new();
        assert_eq!(pods.create(pod("web", 0)), Ok(()));
        assert_eq!(pods.create(pod("db", 2)), Ok(()));
        assert_eq!(
            pods.create(pod("web", 9)),
            Err(StoreError::AlreadyExists(String::from("web")))
        );
        assert_eq!(pods.get("db"), Ok(pod("db", 2)));
        assert_eq!(pods.get("web"), Ok(pod("web", 0)));
        assert_eq!(
            pods.get("cache"),
            Err(StoreError::NotFound(String::from("cache")))
        );

        // The same Store code, now holding services.
        let mut services = Store::new();
        assert_eq!(services.create(service("api", 443)), Ok(()));
        assert_eq!(services.get("api"), Ok(service("api", 443)));
    }
}
