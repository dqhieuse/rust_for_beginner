#[allow(dead_code)]
#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

// Unit struct
struct Unit;

// Tuple struct
struct Pair(i32, f32);

// Struct truyền thống với 2 trường
struct Point {
    x: f32,
    y: f32,
}

// Các struct có thể được tái sử dụng làm trường dữ liệu cho các struct khác
struct Rectangle {
    // Một hình chữ nhật có thể được xác định bằng vị trí top left (Điểm trên cùng bên trái)
    // và bottom right (Điểm dưới cùng bên phải) của nó trong không gian.
    top_left: Point,
    bottom_right: Point,
}

fn main() {
    // Tạo 1 Person struct
    let name = String::from("Duong Quoc Hieu");
    let age: u8 = 21;
    let hieu = Person { name, age };

    println!("{:?}", hieu);

    // Khởi tạo 1 Point
    let point: Point = Point { x: 26.1, y: 20.05 };

    // Truy cập các trường của point trên
    println!("point coordinates: ({} {})", point.x, point.y);

    // Tạo một điểm mới bằng cú pháp cập nhật struct để lấy dữ liệu các trường còn lại từ một struct khác.
    let bottom_right = Point { x: 9.2, ..point };

    // `bottom_right.y` sẽ giống như `point.y` bởi vì thông qua cú pháp cập nhật struct, chúng ta đã
    // lấy trường này từ point.
    println!("Second point: ({} {})", bottom_right.x, bottom_right.y);
    println!("Y of point: {}", point.y);

    // Destructure point bằng `let` binding
    let Point { x: left_edge, y : top_edge } = point;

    let _rectangle = Rectangle {
        // Việc tạo 1 struct cũng là 1 biểu thức
        top_left: Point { x: left_edge, y : top_edge },
        bottom_right: bottom_right,
    };

    // Tạo 1 unit struct
    let _unit = Unit;

    // Tạo 1 tuple struct
    let pair = Pair( 99, 20.2);

    // Truy cập các trường của một tuple struct
    println!("Pair contains {:?} and {:?}", pair.0, pair.1);

    // Destructure 1 tuple struct
    let Pair(integer, decimal) = pair;

    println!("pair contains {:?} and {:?}", integer, decimal);
}
