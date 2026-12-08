use glam::{Vec2, Vec3, Vec4};

use crate::color::Color;

pub struct Vertex<V> {
    pub pos: Vec3,
    pub varying: V,
}
#[derive(Clone)]
pub struct ClipVertex<V> {
    pub pos: Vec4,
    pub varying: V,
}
#[derive(Clone)]
pub struct ScreenVertex<V> {
    pub pos: Vec3,
    pub varying: V,
    pub inv_w: f32,
}

pub trait Interpolate {
    fn lerp(a: &Self, b: &Self, t: f32) -> Self;
    fn bary(a: &Self, b: &Self, c: &Self, w: [f32; 3]) -> Self;
}

pub trait Shader {
    type Varying: Clone + Interpolate;

    fn vertex(&self, vertex: &Vertex<Self::Varying>) -> ClipVertex<Self::Varying>;
    fn fragment(&self, varying: &Self::Varying) -> Option<Color>;
}

impl Interpolate for Vec2 {
    fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
    }
    fn bary(a: &Self, b: &Self, c: &Self, w: [f32; 3]) -> Self {
        Vec2::new(
            a.x * w[0] + b.x * w[1] + c.x * w[2],
            a.y * w[0] + b.y * w[1] + c.y * w[2],
        )
    }
}

impl Interpolate for Vec3 {
    fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        Vec3::new(
            a.x + (b.x - a.x) * t,
            a.y + (b.y - a.y) * t,
            a.z + (b.z - a.z) * t,
        )
    }
    fn bary(a: &Self, b: &Self, c: &Self, w: [f32; 3]) -> Self {
        Vec3::new(
            a.x * w[0] + b.x * w[1] + c.x * w[2],
            a.y * w[0] + b.y * w[1] + c.y * w[2],
            a.z * w[0] + b.z * w[1] + c.z * w[2],
        )
    }
}
