// implement the Pixel struct and traits here
use std::fmt;

#[derive(Debug, Copy, Clone, PartialEq, Display)]
struct Pixel {
    r: u8,
    g: u8,
    b: u8,
}

impl fmt::Display for Pixel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({} + {}i)", self.a, self.b)
    }
}