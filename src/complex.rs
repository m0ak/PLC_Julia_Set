use std::ops::{Add, Mul};

#[derive(Debug, Copy, Clone)]
pub struct Complex {
    pub re: f64,
    pub im: f64, 
}

impl Complex {
    pub fn mag_squared(&self) -> f64 {
        return self.re * self.re + self.im * self.im;
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, other: Complex) -> Self {
        Complex {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, other: Complex) -> Self {
        Complex {
            re: (self.re * other.re - self.im * other.im),
            im: (self.re * other.im + self.im * other.re),
        }
    }
}
