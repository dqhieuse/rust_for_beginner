use std::fmt;
use std::fmt::{Display, Formatter};

struct Circle {
    radius: i32,
}

impl Display for Circle {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Circle of radius: {}", self.radius)
    }
}

fn main() {
    let circle: Circle = Circle { radius: 30 };
    // to_string fn sử dụng triển khai của Display cho kiểu đó
    println!("{}", circle.to_string());

    // Cách để chuyển từ kiểu String -> kiểu số phổ biến là sử dụng .parse.
    // Có thể sử dụng bất kỳ kiểu nào miễn là kiểu đó có triển khai FromStr
    let parsed: i32 = "5".parse().unwrap();
    let turbo_parsed = "26".parse::<i32>().unwrap();

    let sum = parsed + turbo_parsed;
    println!("Sum = {}", sum);
}
