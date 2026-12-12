#[derive(Debug)]
pub struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        email,
        username,
        sign_in_count: 1,
        active: true,
    }
}

pub fn building_structs() -> User {
    let user1 = build_user(String::from("someone@gmail.com"), String::from("someone"));
    let user2 = User {
        email: String::from("another@gmail.com"),
        ..user1
    };
    user2
}

struct Rectangle {
    width: u32,
    height: u32,
}

pub fn get_area_data() -> u32 {
    let area_rect: Rectangle = Rectangle {
        width: 32,
        height: 32,
    };

    area(area_rect)
}

fn area(rectangle: Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
