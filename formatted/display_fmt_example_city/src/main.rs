use std::fmt::{self, Display, Formatter};

struct City {
    name: &'static str,
    // vĩ độ
    lat: f32,
    // kinh độ
    lon: f32,
}

impl Display for City {
    // `f` là một buffer (vùng đệm), và phương thức này phải ghi xâu định dạng vào nó
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let lat_c = if self.lat >= 0.0 { 'N' } else { 'S' };
        let lon_c = if self.lon >= 0.0 { 'E' } else { 'W' };

        // `write!` cũng như `format!`, nhưng nó sẽ ghi xâu định dạng vào trong một buffer `f`.
        write!(
            f,
            "{}: {:.3}°{} {:.3}°{}",
            self.name,
            self.lat.abs(),
            lat_c,
            self.lon.abs(),
            lon_c
        )
    }
}

#[derive(Debug)]
struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

impl Display for Color {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let red = self.red;
        let green = self.green;
        let blue = self.blue;

        write!(
            f,
            "RGB ({}, {}, {}) 0x{:0>2X}{:0>2X}{:0>2X}",
            red, green, blue, red, green, blue
        )
    }
}

fn main() {
    for city in [
        City {
            name: "Hanoi",
            lat: 53.347778,
            lon: -6.259722,
        },
        City {
            name: "Saigon",
            lat: 59.95,
            lon: 10.75,
        },
        City {
            name: "Danang",
            lat: 49.24,
            lon: 1123.2,
        },
    ]
    .iter()
    {
        println!("{}", *city)
    }

    for color in [
        Color {
            red: 128,
            green: 255,
            blue: 90,
        },
        Color {
            red: 0,
            green: 3,
            blue: 254,
        },
        Color {
            red: 0,
            green: 0,
            blue: 0,
        },
    ]
    .iter()
    {
        println!("{}", color)
    }
}
