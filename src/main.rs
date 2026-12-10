mod client;
mod complex;
mod fractal;
mod image;
mod pixel;

use std::env;

const USAGE: &str = "USAGE: julia [OPTION]
Options:
    --width INT         image width in pixels (required)
    --height INT        image height in pixels (required)
    --o FILE            output filename (PPM P6 format, default: julia.ppm)
    --max-iter INT      maximum iterations (default: 300)
    --c REAL,REAL       Julia set constant (default: -0.7,0.27015)
    --center REAL,REAL  viewport center (default: 0.0,0.0)
    --zoom FLOAT        magnification factor (default: 1.0)";

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("{USAGE}");
        return;
    }

    match client::parse_args(args) {
        Ok((fractal, filename)) => {
            let image = fractal.render();
            let count = image.get_black_pixel_count();
            match client::save_ppm(&image, &filename, "P6") {
                Ok(()) => println!("Julia set saved to {} (pixel check: {}", filename, count),
                Err(e) => println!("{}", e),
            }
        }
        Err(msg) => println!("{}", msg),
    }
}
