use crate::{complex::Complex, image::Image, pixel::Pixel};

pub type ColorFn = fn(usize, usize) -> Pixel;

// Grayscale with inversion
fn default_color_fn(iter: usize, max_iter: usize) -> Pixel {
    let v = 255 - (255.0 * iter as f64 / max_iter as f64) as u8; 
    Pixel { r: v, g: v, b: v }
}

pub struct Fractal {
    pub width: usize,
    pub height: usize,
    pub max_iter: usize,
    pub c: Complex,
    pub zoom: f64,
    pub center: Complex,
    pub color_fn: Option<ColorFn>,
}

impl Fractal {
    pub fn render(&self) -> Image {
        let mut image = Image::new(self.width, self.height);
        let scale_x = 3.0 / self.zoom / self.width as f64;
        let scale_y = 3.0 / self.zoom / self.height as f64;
        let color_fn = self.color_fn.unwrap_or(default_color_fn);

        for y in 0..self.height {
            for x in 0..self.width {
                let zx = self.center.re + (x as f64 - self.width as f64 / 2.0) * scale_x;
                let zy = self.center.im + (y as f64 - self.height as f64 / 2.0) * scale_y;
                let z0 = Complex {re: zx, im: zy};

                let pixel = match self.check_pixel(z0) {
                    Some(iter) => color_fn(iter, self.max_iter),
                    None => Pixel {r: 0, g: 0, b: 0},
                };
                *image.get_mut(x, y).unwrap() = pixel;
            }
        }
        return image;
    }
    
    pub fn check_pixel(&self, z0: Complex) -> Option<usize> {
        let mut z = z0;

        for iteration in 0..self.max_iter {
            z = z * z + self.c;
            
            if z.mag_squared() > 4.0 {
                return Some(iteration);
            }
        }
        return None;
    }
}
