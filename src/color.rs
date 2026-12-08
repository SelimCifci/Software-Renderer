use crate::shader::Interpolate;

#[derive(Clone, Copy)]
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
}
impl From<Color> for u32 {
    fn from(color: Color) -> Self {
        let r = (color.r * 255.0).round() as u32;
        let g = (color.g * 255.0).round() as u32;
        let b = (color.b * 255.0).round() as u32;

        (r << 16) | (g << 8) | b
    }
}
impl Interpolate for Color {
    fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        Color::new(
            a.r + (b.r - a.r) * t,
            a.g + (b.g - a.g) * t,
            a.b + (b.b - a.b) * t,
        )
    }
    fn bary(a: &Self, b: &Self, c: &Self, w: [f32; 3]) -> Self {
        let r = a.r * w[0] + b.r * w[1] + c.r * w[2];
        let g = a.g * w[0] + b.g * w[1] + c.g * w[2];
        let b = a.b * w[0] + b.b * w[1] + c.b * w[2];
        Color::new(r, g, b)
    }
}
