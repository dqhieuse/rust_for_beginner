fn main() {
    let logical: bool = true;

    let a_float: f64 = 26.10; // chú thích kiểu thông thường
    let an_integer = 2005i32; // chú thích kiểu bằng hậu tố

    // Nếu không chú thích biến, kiểu của biến được xác định theo mặc định
    let default_float = 4.7;
    let default_integer = 10;

    // Kiểu dữ liệu của biến có thể được Rust suy ra theo ngữ cảnh
    let mut inferred_type = 12; // Kiểu i64 được suy ra dựa theo dòng code khác
    inferred_type = 261020052610i64;

    // Một biến mutable (dùng từ khoá `mut` trước tên biến) thì có thể thay đổi giá trị
    let mut mutable = 12;
    mutable = 21;

    mutable = "Hieu"; // Lỗi biên dịch sẽ xảy ra! Vì không thể thay đổi kiểu dữ liệu của

    let mutable = "Duong Quoc"; // Các biến có thể được ghi đè bằng shadowing.
}
