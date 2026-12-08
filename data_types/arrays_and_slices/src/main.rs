use std::mem;

// Hàm borrow 1 slices
fn analyze_slice(slice: &[i32]) {
    println!("SLICE: {:?}", slice);
    println!("First element of the slice: {}", slice[0]);
    println!("The slice has {} elements.", slice.len());
}

fn main() {
    // Mảng có kích thước cố định. (Ở đây có chú thích type signature của mảng,
    // nhưng việc chú thích này là không bắt buộc)
    let xs: [i32; 5] = [1, 2, 3, 4, 5];

    // Tất cả các phần tử trong mảng có thể được khởi tạo với cùng 1 giá trị
    let ys: [i32; 500] = [0; 500];

    // Chỉ mục các phần tử của mảng bắt đầu bằng 0
    println!("First element of the array: {}", xs[0]);
    println!("Second element of the array: {}", ys[1]);

    // `len` trả về số lượng phần tử có trong mảng
    println!("Number element in the array: {}", xs.len());

    // Mảng được cấp phát vùng nhớ trên bộ nhớ Stack
    println!("Array occupies {} bytes.", mem::size_of_val(&ys));

    // Mảng có thể tự động borrow dưới dạng slices
    println!("Borrow the whole array as a slice.");
    analyze_slice(&xs);

    // Slice có thể trỏ tới 1 phần của một mảng dưới dạng:
    // [starting_index..ending_index]
    // starting_index: vị trí đầu tiên của slice
    // ending_index: vị trí cuối cùng của slice + 1
    println!("borrow a section of the array as a slice:");
    analyze_slice(&xs[2..4]);

    // Ví dụ về slice rỗng `&[]`
    let empty_arr: [i32; 0] = [];
    assert_eq!(&empty_arr, &[]);
    assert_eq!(&empty_arr, &[][..]); // Giống ở trên nhưng dài dòng hơn

    // Truy cập chỉ mục ngoài giới hạn của mảng gây ra lỗi biên dịch
    // println!("{}", xs[5]);

}
