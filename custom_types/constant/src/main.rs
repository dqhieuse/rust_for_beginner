static LANGUAGE: &str = "Rust";
static mut LANGUAGE_2: &str = "Java";
static THRESHOLD: i32 = 10;

fn is_big(n: i32) -> bool {
    // Truy cập tới hằng số trong phạm vi hàm
    n > THRESHOLD
}

fn main() {
    let n = 16;

    println!("This is {}", LANGUAGE);
    println!("The threshold is {}", THRESHOLD);
    println!("{} is {}", n, if is_big(n) { "big" } else { "small" });

    // Lỗi: Không thể sửa một hằng số! (Do không có từ khoá `mut`)
    // THRESHOLD = 5;
    // LANGUAGE = "C";

    // Lỗi: Truy cập hoặc sửa đổi một static mutable variable là không an toàn
    unsafe {
        let mut language_2 = LANGUAGE_2;
        println!("This static mutable variable is {}", language_2);
        LANGUAGE_2 = "C++";
        language_2 = LANGUAGE_2;
        println!("This static mutable variable after changed is {}", language_2);
    }
}
