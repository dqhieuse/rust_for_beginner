fn main() {
    let mut count = 0u32;

    // Basic loop
    loop {
        count = count + 1;

        if count == 3 {
            println!("three");

            continue;
        }

        println!("{}", count);

        if count == 5 {
            println!("OK, enough");

            break;
        }
    }

    // Vòng lặp lồng nhau
    'outer: loop {
        println!("Entered the outer loop");

        'inter: loop {
            println!("Entered the inter loop");

            break 'outer;
        }
        println!("This line will never be reached");
    }

    println!("Exited the outer loop");

    // Trả về giá trị từ loop
    let mut counter = 0u32;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    assert_eq!(result, 20);
}
