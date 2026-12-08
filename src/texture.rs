use std::path::Path;

use crate::color::Color;

pub struct Texture {
    buffer: Vec<Color>,
    width: usize,
    height: usize,
}

impl Texture {
    pub fn from_color(width: usize, height: usize, color: Color) -> Self {
        Self {
            buffer: vec![color; width * height],
            width,
            height,
        }
    }
    pub fn check_pattern(width: usize, height: usize, pattern_size: usize) -> Self {
        let mut buffer = Vec::<Color>::with_capacity(width * height);

        for y in 0..height {
            let y_in = (y / pattern_size) % 2 == 0;
            for x in 0..width {
                let x_in = (x / pattern_size) % 2 == 0;
                if y_in == x_in {
                    buffer.push(Color::new(1.0, 0.0, 1.0));
                } else {
                    buffer.push(Color::new(0.0, 0.0, 0.0));
                }
            }
        }

        Self {
            buffer,
            width,
            height,
        }
    }
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, image::ImageError> {
        let img = image::open(path)?.into_rgb32f();
        let (w, h) = img.dimensions();
        let (width, height) = (w as usize, h as usize);
        let mut buffer = Vec::with_capacity(width * height);

        for y in (0..h).rev() {
            for x in 0..w {
                let [r, g, b] = img.get_pixel(x, y).0;
                buffer.push(Color::new(r, g, b));
            }
        }

        Ok(Self {
            buffer,
            width,
            height,
        })
    }

    pub fn at_usize(&self, x: usize, y: usize) -> Color {
        self.buffer[y * self.width + x]
    }
    pub fn at_f32(&self, x: f32, y: f32) -> Color {
        let x = ((x * self.width as f32) as usize).clamp(0, self.width - 1);
        let y = ((y * self.height as f32) as usize).clamp(0, self.height - 1);
        self.buffer[y * self.width + x]
    }
    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
}
