#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const WHITE: Color = Color::rgba(255, 255, 255, 255);

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

pub fn parse_color(input: &str) -> Option<Color> {
    let s = input.trim().to_lowercase();
    match s.as_str() {
        "red" => Some(Color::rgba(255, 0, 0, 255)),
        "green" => Some(Color::rgba(0, 128, 0, 255)),
        "blue" => Some(Color::rgba(0, 0, 255, 255)),
        "black" => Some(Color::rgba(0, 0, 0, 255)),
        "white" => Some(Color::rgba(255, 255, 255, 255)),
        "gray" => Some(Color::rgba(128, 128, 128, 255)),
        _ if s.starts_with('#') && s.len() == 7 => {
            let r = u8::from_str_radix(&s[1..3], 16).ok()?;
            let g = u8::from_str_radix(&s[3..5], 16).ok()?;
            let b = u8::from_str_radix(&s[5..7], 16).ok()?;
            Some(Color::rgba(r, g, b, 255))
        }
        _ => None,
    }
}
