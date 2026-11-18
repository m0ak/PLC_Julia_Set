// implement the Image struct and traits here
struct Image {
    width: u32,
    height: u32,
    data: Vec<Pixel>,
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
    // get, get_mut, get_black_pixel_count in here
}
