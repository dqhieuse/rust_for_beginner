enum WebEvent {
    PageLoad,
    PageUnload,
    KeyPress(char),
    Paste(String),
    Click { x: i32, y: i32 },
}

fn inspect(event: WebEvent) {
    match event {
        WebEvent::PageLoad => {
            println!("Page loaded...")
        }
        WebEvent::PageUnload => {
            println!("Page unloaded!")
        }
        WebEvent::KeyPress(c) => {
            println!("Pressed '{}'.", c)
        }
        WebEvent::Paste(s) => {
            println!("Pasted: \"{}\"", s)
        }
        WebEvent::Click { x, y } => {
            println!("Clicked at: x = {}, y = {}", x, y)
        }
    }
}

// =================================TYPE ALIASES (Bí danh)==========================================
enum VeryVerboseEnumOfThingsToDoWithNumbers {
    Add,
    Subtract,
}

// Tạo 1 type alias
type Operations = VeryVerboseEnumOfThingsToDoWithNumbers;

fn main() {
    let pressed = WebEvent::KeyPress('x');
    // `to_owned()` tạo một owned `String` từ một string slice
    let pasted = WebEvent::Paste("my text".to_owned());
    let click = WebEvent::Click { x: 20, y: 80 };
    let load = WebEvent::PageLoad;
    let unload = WebEvent::PageUnload;

    inspect(pressed);
    inspect(pasted);
    inspect(click);
    inspect(load);
    inspect(unload);

    // Chúng ta có thể dùng các biến thể của `enum` thông qua alias của nó
    let add = Operations::Add;
}
