#![allow(dead_code)]

enum Status {
    Rich,
    Poor,
}

enum Work {
    Civilian,
    Soldier,
}

fn main() {

    // Sử dụng `use` để dùng các name trong `enum` mà không cần xác định
    // scope một cách thủ công
    use crate::Status::{Poor, Rich};
    // Tự động `use` tất cả các name trong `Work`
    use crate::Work::*;

    // Tương đương với Status::Poor
    let status = Poor;

    // Tương đương với Work::Civilian
    let work = Civilian;

    match status {
        Rich => {println!("The rich have lots of money!")}
        Poor => {println!("You are Poor...")}
    }

    match work {
        Civilian => println!("Civilians work!"),
        Soldier  => println!("Soldiers fight!"),
    }

}
