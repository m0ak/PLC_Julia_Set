use std::fs;
use std::io::Write;
use crate::complex::Complex;
use crate::fractal::Fractal;
use crate::image::Image;

fn parse_complex(value: &str, name: &str) -> Result<Complex, String> {
    let parts: Vec<&str> = value.split(',').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid format for --{name}. Use --{name} re,im"));
    }
    let re = parts[0].parse::<f64>().map_err(|_| format!("Invalid real part for --{name}"))?;
    let im = parts[1].parse::<f64>().map_err(|_| format!("Invalid imaginary part for --{name}"))?;
    Ok(Complex {re, im})
}

pub fn parse_args(args: Vec<String>) -> Result<(Fractal, String), String> {
    let mut width: Option<usize> = None;
    let mut height: Option<usize> = None;
    let mut max_iter: usize = 300;
    let mut c = Complex {re: -0.7, im: 0.27015};
    let mut center = Complex {re: 0.0, im: 0.0};
    let mut zoom: f64 = 1.0;
    let mut output = String::from("julia.ppm");

    let mut i = 1;
    while i < args.len() {
        let key = args[i].as_str();

        if !matches!(key, "--width" | "--height" | "--max-iter" | "--c" | "--center" | "--zoom" | "--o") {
            return Err(format!("Unknown argument: {key}"));
        }

        let value = args.get(i+1).ok_or_else(|| format!("Missing value for {key}"))?;

        match key {
            "--width" => {
                width = Some(value
                                .parse::<usize>()
                                .map_err(|_| "Invalid width".to_string())?);
            }
            "--height" => {
                height = Some(value
                                .parse::<usize>()
                                .map_err(|_| "Invalid height".to_string())?);
            }
            "--max-iter" => {
                max_iter = value
                    .parse::<usize>()
                    .map_err(|_| "Invalid max-iter".to_string())?;
            }
            "--zoom" => {
                zoom = value
                    .parse::<f64>()
                    .map_err(|_| "Invalid zoom".to_string())?;
            }
            "--c" => c = parse_complex(value, "c")?,
            "--center" => center = parse_complex(value, "center")?,
            "--o" => output = value.clone(),
            // should never be reached because of if !matches!(...) at start of while
            _ => return Err(format!("Unknown argument: {key}")),
        }
        i += 2;
    }

    let width = width.ok_or_else(|| "Missing required argument: --width".to_string())?;
    let height = height.ok_or_else(|| "Missing required argument: --height".to_string())?;

    Ok((
        Fractal {width, height, max_iter, c, zoom, center, color_fn: None},
        output,
    ))
}

pub fn save_ppm_p6(image: &Image, filename: &str) -> std::io::Result<()> {
    let mut file = fs::File::create(filename)?;
    file.write_all(format!("P6\n{} {}\n255\n", image.width, image.height).as_bytes())?;

    for y in 0..image.height {
        for x in 0..image.width {
            let pixel = image.get(x, y).unwrap();
            file.write_all(&[pixel.r, pixel.g, pixel.b])?;
        }
    }
    Ok(())
}


// do not change code below
pub fn save_ppm(image: &Image, filename: &str, format: &str) -> std::io::Result<()> {
    if format == "P3" {
        save_ppm_p3(image, filename)
    } else if format == "P6" {
        save_ppm_p6(image, filename)
    } else {
        Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "Unsupported PPM format"))
    }
}

pub fn save_ppm_p3(image: &Image, filename: &str) -> std::io::Result<()> {
let mut s = String::new();
    s.push_str(&format!("P3\n{} {}\n255\n", image.width, image.height));
    
    for y in 0..image.height {
        for x in 0..image.width {
            let pixel = image.get(x, y).unwrap();
            s.push_str(&format!("{}\n", pixel));
        }
    }

    fs::write(filename, s)?;

    Ok(())
}
