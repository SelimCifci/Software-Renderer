use crate::color::Color;

pub struct Framebuffer {
    c_buffer: Vec<u32>,
    z_buffer: Vec<f32>,
    clear_color: u32,
    width: usize,
    height: usize,
}
impl Framebuffer {
    pub fn new(clear_color: Color, width: usize, height: usize) -> Self {
        Self {
            c_buffer: vec![clear_color.into(); width * height],
            z_buffer: vec![1.0_f32; width * height],
            clear_color: clear_color.into(),
            width,
            height,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
    pub fn c_buffer(&self) -> &[u32] {
        &self.c_buffer
    }

    pub fn clear(&mut self) {
        self.c_buffer.fill(self.clear_color);
        self.z_buffer.fill(1.0);
    }
    pub fn set_pixel(&mut self, pos: (usize, usize), z: f32, color: u32) {
        let i = pos.1 * self.width + pos.0;
        self.c_buffer[i] = color;
        self.z_buffer[i] = z;
    }
    pub fn test_z(&self, pos: (usize, usize), z: f32) -> bool {
        self.z_buffer[pos.1 * self.width + pos.0] >= z
    }
}
