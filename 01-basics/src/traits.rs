//! Lesson: traits.
//!
//!     cargo test -p basics traits
//!
//! Read the worked example first, then replace each `todo!()`.
#![allow(dead_code)]

use std::fmt;

// ---------------------------------------------------------------------------
// Worked example (read, don't edit)
// ---------------------------------------------------------------------------

// A trait is a set of methods that a type promises to have.
// It describes shared BEHAVIOUR: "anything that can greet".
// (Other languages call this an interface.)
trait Greet {
    // Required method: no body. Every type that implements Greet must write it.
    fn name(&self) -> String;

    // Default method: has a body. Types get it for free,
    // but they are allowed to replace (override) it.
    // Notice it can call the other trait methods through `self`.
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person {
    first: String,
    last: String,
}

struct Robot {
    serial: u32,
}

// `impl Trait for Type` keeps the promise for one type.
impl Greet for Person {
    fn name(&self) -> String {
        format!("{} {}", self.first, self.last)
    }
    // no `greet` here: Person uses the default one
}

impl Greet for Robot {
    fn name(&self) -> String {
        format!("unit-{}", self.serial)
    }

    // Robot overrides the default.
    fn greet(&self) -> String {
        format!("BEEP. {} ONLINE.", self.name())
    }
}

// `&impl Greet` means "a reference to ANY type that implements Greet".
// One function now works for Person, Robot, and any type added later.
// (Next lesson, generics, explains what this really is.)
fn welcome(guest: &impl Greet) -> String {
    guest.greet()
}

// Traits from the standard library work the same way.
// `Display` controls how a type prints with `{}`.
// Implement it once, and you get `.to_string()` for free.
impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // write! is like format!, but writes into `f`
        write!(f, "{} {}", self.first, self.last)
    }
}

// And `#[derive(Debug, Clone, PartialEq, Default)]`? Each of those is a
// trait too. `derive` is a macro that writes the `impl` block for you.
// You only write it by hand when you want different behaviour.

// ---------------------------------------------------------------------------
// Exercises
// ---------------------------------------------------------------------------

// Anything Kubernetes can manage: it has a kind ("Pod", "Service")
// and a name.
trait Resource {
    fn kind(&self) -> &str;
    fn name(&self) -> &str;

    // 3. Default method: return "kind/name", for example "Service/web".
    //    Use the two methods above through `self`.
    fn id(&self) -> String {
        format!("{}/{}", self.kind(), self.name())
    }
}

#[derive(Debug, PartialEq)]
struct Pod {
    name: String,
    namespace: String,
    restarts: u32,
}

#[derive(Debug, PartialEq)]
struct Service {
    name: String,
    port: u16,
}

// 1. Implement Resource for Service. Its kind is "Service".
//    Hint: return `&self.name` from `name`. A &String turns into a &str
//    automatically.
impl Resource for Service {
    fn kind(&self) -> &str {
        "Service"
    }

    fn name(&self) -> &str {
        &self.name
    }
}

// 2. Implement Resource for Pod. Its kind is "Pod".
impl Resource for Pod {
    fn kind(&self) -> &str {
        "Pod"
    }

    fn name(&self) -> &str {
        &self.name
    }

    // 4. Override the default `id`: pods live in a namespace, so a pod's id
    //    is "Pod/namespace/name", for example "Pod/shop/web-1".
    fn id(&self) -> String {
        format!("{}/{}/{}", self.kind(), &self.namespace, &self.name)
    }
}

// 5. Make Pod printable with `{}`:
//      "web-1 in shop (2 restarts)"
//    Copy the shape of the Display impl in the worked example.
impl fmt::Display for Pod {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} in {} ({} restarts)",
            self.name, self.namespace, self.restarts
        )
    }
}

// 6. A Service with no settings should be named "unnamed" on port 80.
//    `#[derive(Default)]` would give an empty name and port 0, which is
//    wrong here, so write the impl by hand.
//    Hint: the trait has one method, `fn default() -> Self`. It takes no
//    `self`, like `Counter::new` in the warm-up. `Self` means "Service".
impl Default for Service {
    fn default() -> Self {
        Service {
            name: String::from("unnamed"),
            port: 80,
        }
    }
}

// 7. Write one function that works for ANY Resource:
//      a Pod called "web-1"  -> "Pod: web-1"
//      a Service called "db" -> "Service: db"
//    Look at `welcome` in the worked example for the parameter type.
fn label(resource: &impl Resource) -> String {
    format!("{}: {}", resource.kind(), resource.name())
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

    fn service(name: &str, port: u16) -> Service {
        Service {
            name: name.to_string(),
            port,
        }
    }

    #[test]
    fn t0_worked_example() {
        let ada = Person {
            first: String::from("Ada"),
            last: String::from("Lovelace"),
        };
        let r2 = Robot { serial: 42 };
        assert_eq!(ada.greet(), "Hello, Ada Lovelace!");
        assert_eq!(r2.greet(), "BEEP. unit-42 ONLINE.");
        assert_eq!(welcome(&ada), "Hello, Ada Lovelace!");
        assert_eq!(welcome(&r2), "BEEP. unit-42 ONLINE.");
        assert_eq!(ada.to_string(), "Ada Lovelace");
        assert_eq!(format!("<{ada}>"), "<Ada Lovelace>");
    }

    #[test]
    fn t1_service_resource() {
        let svc = service("web", 80);
        assert_eq!(svc.kind(), "Service");
        assert_eq!(svc.name(), "web");
    }

    #[test]
    fn t2_pod_resource() {
        let p = pod("web-1", "shop", 2);
        assert_eq!(p.kind(), "Pod");
        assert_eq!(p.name(), "web-1");
    }

    #[test]
    fn t3_default_id() {
        assert_eq!(service("web", 80).id(), "Service/web");
        assert_eq!(service("db", 5432).id(), "Service/db");
    }

    #[test]
    fn t4_pod_id_override() {
        assert_eq!(pod("web-1", "shop", 2).id(), "Pod/shop/web-1");
        assert_eq!(pod("dns", "kube-system", 0).id(), "Pod/kube-system/dns");
    }

    #[test]
    fn t5_display() {
        let p = pod("web-1", "shop", 2);
        assert_eq!(p.to_string(), "web-1 in shop (2 restarts)");
        assert_eq!(format!("[{p}]"), "[web-1 in shop (2 restarts)]");
    }

    #[test]
    fn t6_default_service() {
        assert_eq!(Service::default(), service("unnamed", 80));
    }

    #[test]
    fn t7_label() {
        assert_eq!(label(&pod("web-1", "shop", 2)), "Pod: web-1");
        assert_eq!(label(&service("db", 5432)), "Service: db");
    }
}
