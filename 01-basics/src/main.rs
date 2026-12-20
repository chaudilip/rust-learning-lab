mod borrow_rules;
mod collections;
mod combinators;
mod concurrency;
mod enums;
mod generics;
mod iterators;
mod lifetimes;
mod methods;
mod results;
mod structs;
mod threads;
mod trait_objects;
mod traits;
mod warmup;

fn main() {
    println!("Hello, world!");
    // borrow_rules::return_string_();
    let result = structs::building_structs();
    println!("{:?}", result);
    methods::get_reactangle_area();
}
