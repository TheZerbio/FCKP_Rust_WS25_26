use std::time::Instant;
use image::{ImageBuffer, Rgb};
use rayon::prelude::*;
use num_complex::Complex;

struct MandelPixel(u8);

impl MandelPixel {
    fn to_bytes(&self) -> [u8; 3] {
        [self.0, self.0, self.0]
    }
}

pub fn task2() {
    let width = 1600;
    let height = 1600;
    let max_iter = 1000;

    let start = Instant::now();
    let pixels = render(width, height, max_iter);
    let time_old_ms = start.elapsed().as_millis();
    println!("Time old ms : {}", time_old_ms);

    let start = Instant::now();
    let pixels_parallel = render_rayon(width, height, max_iter);
    let time_new_ms = start.elapsed().as_millis();
    println!("Time new ms : {}", time_new_ms);

    let buffer = ImageBuffer::<Rgb<u8>, _>::from_raw(width, height, pixels).unwrap();
    buffer.save("mandelbrot_old.png").expect("Failed to save image");

    let buffer = ImageBuffer::<Rgb<u8>, _>::from_raw(width, height, pixels_parallel).unwrap();
    buffer.save("mandelbrot_new.png").expect("Failed to save image");

    println!("Speedup: {}", time_old_ms/time_new_ms);

}


// Parallelize this function!
fn render(width: u32, height: u32, max_iter: u32) -> Vec<u8> {

    // Generate Vec<MandelPixel>
    let mut raw_pixels = Vec::with_capacity((width * height) as usize);
    for i in 0..(width * height) {
        let x = i % width;
        let y = i / width;

        let cx = (x as f64 / width as f64) * 3.0 - 2.25;
        let cy = (y as f64 / height as f64) * 3.0 - 1.5;

        let mp = mandelbrot_pixel(cx, cy, max_iter);
        raw_pixels.push(mp);
    }

    // Convert Vec<MandelPixel> to Vec<u8>
    raw_pixels
        .into_iter()
        .flat_map(|p| p.to_bytes())
        .collect()

}

fn render_rayon(width: u32, height: u32, max_iter: u32) -> Vec<u8> {

    let raw_pixels = (0..(width * height)).into_par_iter().map(|i| {
        let x = i % width;
        let y = i / width;

        let cx = (x as f64 / width as f64) * 3.0 - 2.25;
        let cy = (y as f64 / height as f64) * 3.0 - 1.5;

        mandelbrot_pixel(cx, cy, max_iter)
    }).collect::<Vec<_>>();

    // Convert Vec<MandelPixel> to Vec<u8>
    raw_pixels
        .into_iter()
        .flat_map(|p| p.to_bytes())
        .collect()

}

fn mandelbrot_pixel(cx: f64, cy: f64, max_iter: u32) -> MandelPixel {
    let mut z = Complex::new(0.0, 0.0);
    let c = Complex::new(cx, cy);

    for i in 0..max_iter {
        if z.norm_sqr() > 4.0 {
            return MandelPixel(255 - (i as f64 / max_iter as f64 * 255.0) as u8);
        }
        z = z * z + c;
    }
    MandelPixel(0)
}
