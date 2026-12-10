use crate::pixel::Pixel;

pub struct Image {
    pub width: usize,
    pub height: usize,
    pub data: Vec<Pixel>,
}
impl Image {
    pub fn new(width: usize, height: usize ) -> Self {
        let pixels: Vec<Pixel> = vec![Pixel {r: 0, g: 0, b: 0}; width*height];
        Image {
            width,
            height,
            data: pixels,
        }
    }
    #[allow(dead_code)]
    pub fn get(&self, x: usize, y: usize) -> Option<&Pixel> {
        if x < self.width && y < self.height {
            self.data.get(y * self.width + x)
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut Pixel> {
        if x < self.width && y < self.height {
        self.data.get_mut(y * self.width + x)
        } else {
        None
        }
    }

    pub fn get_black_pixel_count(&self) -> u32 {
        self.data.iter().filter(|p| p.r == 0 && p.g == 0 && p.b == 0).count() as u32
    }
}
