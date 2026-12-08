fn main() {
    // Literals là một giá trị thể hiện chính nó, ví dụ như số nguyên 42, chuỗi "Hello, world!", hoặc giá trị boolean true.
    // Ví dụ: 100 là một numberic literals
    let i: u32 = 100;

    // Phép cộng 2 số nguyên
    println!("1 + 2 = {}", 1u8 + 2);

    // Phép trừ 2 số nguyên
    println!("1 - 2 = {}", 1i8 - 2);
    //        ^^^^
    // Ở trường hợp này không thể sử dụng các kiểu số nguyên có tiền tố là u*
    // Bởi vì phép toán này sẽ có dạng i8 + i8 = i8 (cùng kiểu dữ liệu)
    // Kiểu dữ liệu u* là số nguyên không âm -> Không thể biên dịch

    // Short-circuiting boolean logic (các phép toán logic: hội, tuyển, phủ định)
    println!("true AND false is {}", true && false);
    println!("true OR false is {}", true || false);
    println!("NOT true is {}", !true);

    // Các toán tử bit-wise (Thao tác bit)
    println!("0011 AND 0101 is {:04b}", 0011u32 & 0101);
    println!("0011 OR 0101 is {:04b}", 0b0011u32 | 0b0101);
    println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);
    println!("1 << 5 is {}", 1u32 << 5);
    println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2);

    // Sử dụng dấu gạch dưới để việc biểu diễn số được sáng sủa và dễ đọc hơn!
    println!("One million is writen as {}", 1_000_000);
}
