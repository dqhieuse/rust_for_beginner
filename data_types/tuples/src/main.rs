use std::fmt::{Display, Formatter};

// Tuples có thể được sử dụng như đối số của hàm cũng như có thể dùng làm giá trị trả về
fn reverse(pair: (i32, bool)) -> (bool, i32) {
    // Từ khoá `let` có thể được dùng để gán, liên kết (binding) các phần tử của tuple với các biến
    let (integer, boolean) = pair;

    (boolean, integer)
}

// ======================================PRACTICE===================================================
#[derive(Debug)]
struct Matrix(f32, f32, f32, f32);

impl Display for Matrix {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "( {} {} )\n( {} {} )", self.0, self.1, self.2, self.3)
    }
}

fn transpose(matrix: Matrix) -> Matrix {
    Matrix(matrix.0, matrix.2, matrix.1, matrix.3)
}

fn main() {
    // Đây là 1 tuple với nhiều giá trị có kiểu dữ liệu khác nhau
    let long_tuple = (
        1u8, 2u16, 3u32, 4u64, -1i8, -2i16, -3i32, -4i64, 0.1f32, 0.2f64, 'a', true,
    );

    // Các giá trị của tuple được lấy ra thông qua chỉ mục (bắt đầu từ 0)
    println!("Long tuple first value: {}", long_tuple.0);
    println!("Long tuple second value: {}", long_tuple.1);

    // Một tuple có thể là phần tử của tuple một cha
    // let tuple_of_tuple = ((1u8, 2u16, 2i32), (4u64, -1i8), -2i16);

    // Nhưng các tuple dài (có nhiều hơn 12 phần tử) lại không thể in ra dữ liệu
    // let too_long_tuple = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    // println!("too long tuple: {:?}", too_long_tuple);

    let pair = (1, true);
    println!("The reverse pair is: {:?}", reverse(pair));

    // Để tạo tuple chỉ có 1 phần tử, bắt buộc cần phải có dấu phẩy ở cuối
    // để phân biệt tuple đó với một literal nằm trong cặp dấu ngoặc đơn.
    println!("one element tuple: {:?}", (2610u16,));
    println!("just an integer: {}", (10u8));

    // Có thể huỷ cấu trúc (destructured) tuple thành các phần tử bên trong nó bằng cách
    // dùng binding (đã nói ở trên)
    let tuple = (1, "hello", 4.5, true);

    let (a, b, c, d) = tuple;
    println!("{:?}, {:?}, {:?}, {:?}", a, b, c, d);

    let matrix = Matrix(1.1, 1.2, 2.1, 2.2);
    println!("{}", matrix);

    // ======================================PRACTICE===================================================
    println!("Matrix:\n{}", matrix);
    println!("Transpose:\n{}", transpose(matrix));
}
