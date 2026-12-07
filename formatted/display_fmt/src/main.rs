use std::fmt;

// Define a structure for which `fmt::Display` will be implemented
struct Structure(i32);

// To use the `{}` marker, the trait `fmt::Display` must be implemented
// manually for the type.
impl fmt::Display for Structure {
    // This trait requires `fmt` func with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// Một cấu trúc chứa hai số. Ở đây, `Debug` sẽ được derived để
// đối chiếu kết quả với `Display`.
#[derive(Debug)]
struct MinMax(i64, i64);

// Triển khai `Display` cho `MinMax`
impl fmt::Display for MinMax {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

// Định nghĩa 1 cấu trúc mà ở đó các trường được đặt tên dùng cho việc
// so sánh với MinMax
#[derive(Debug)]
struct Point2D {
    x: f64,
    y: f64,
}

// Triển khai `Display` cho `Point2D`
impl fmt::Display for Point2D {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "x: {}, y: {}", self.x, self.y)
    }
}

// =========================PRACTICE=================================
#[derive(Debug)]
struct Complex {
    real: f64,
    imag: f64,
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} + {}i", self.real, self.imag)
    }
}

fn main() {
    let minmax = MinMax(7, 4);

    println!("Compare structure MinMax:");
    println!("Display: {}", minmax);
    println!("Debug: {:?}", minmax);

    let big_range = MinMax(-300, 300);
    let small_range = MinMax(-3, 3);

    println!(
        "The big range is {big} and the small is {small}",
        small = small_range,
        big = big_range
    );

    let point2d = Point2D { x: 2.4, y: 2.6 };

    println!("Compare structure Point2D:");
    println!("Display: {}", point2d);
    println!("Debug: {:?}", point2d);

    // Câu lệnh dưới này khi chạy sẽ bị lỗi. Mặc dù cả `Debug` và `Display`
    // đều được triển khai, tuy nhiên `{:b}` lại yêu cầu triển khai `fmt::Binary`.
    // println!("What does Point2D look like in binary: {:b}?", point2d);

    // =========================PRACTICE=================================
    let complex = Complex {
        real: 3.3,
        imag: 7.2
    };

    println!("Display: {}", complex);
    println!("Debug: {:?}", complex);
}
