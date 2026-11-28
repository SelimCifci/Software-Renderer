pub struct Framebuffer {
    c_buffer: Vec<u32>,
    z_buffer: Vec<f32>,
    clear_color: u32,
    width: usize,
    height: usize,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize, clear_color: u32) -> Self {
        Self {
            c_buffer: vec![clear_color; width * height],
            z_buffer: vec![1.0f32; width * height],
            clear_color,
            width,
            height,
        }
    }

    pub fn get_c_buffer(&self) -> &[u32] {
        &self.c_buffer
    }
    pub fn get_width(&self) -> usize {
        self.width
    }
    pub fn get_height(&self) -> usize {
        self.height
    }

    pub fn clear_c_buffer(&mut self) {
        self.c_buffer.fill(self.clear_color);
    }
    pub fn clear_z_buffer(&mut self) {
        self.z_buffer.fill(1.0);
    }

    pub fn draw_pixel(&mut self, x: usize, y: usize, color: u32) {
        self.c_buffer[self.width * y + x] = color;
    }
}
