#[derive(Debug, Clone, Copy)]
pub struct Color {
    r: f32,
    g: f32,
    b: f32,
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32) -> Self {
        Self {
            r: r.clamp(0.0, 1.0),
            g: g.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
        }
    }
    pub fn assign(&mut self, r: f32, g: f32, b: f32) {
        self.r = r.clamp(0.0, 1.0);
        self.g = g.clamp(0.0, 1.0);
        self.b = b.clamp(0.0, 1.0);
    }
}
impl From<Color> for u32 {
    fn from(color: Color) -> Self {
        let r = (color.r * 255.0).round() as u32;
        let g = (color.g * 255.0).round() as u32;
        let b = (color.b * 255.0).round() as u32;

        (r << 16) | (g << 8) | b
    }
}
