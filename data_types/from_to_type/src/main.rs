use std::convert::From;

#[warn(dead_code)]
#[derive(Debug)]
struct Number {
    value: i32,
}

impl From<i32> for Number {
    fn from(value: i32) -> Self {
        Number { value: value }
    }
}

fn main() {
    let my_str = "hello";
    let my_string = String::from(my_str);

    println!("str to String: {my_string}");

    let num = Number::from(2005);
    println!("i32 to Number: {:?}", num);

    let int = 5;
    let num: Number = int.into();
    println!("My number is: {:?}", num);
}
