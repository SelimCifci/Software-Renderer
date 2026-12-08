use glam::{Vec3, Vec4};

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
    fn bary(v0: &Self, v1: &Self, v2: &Self, w: [f32; 3]) -> Self;
}

pub trait Shader {
    type Varying: Clone + Interpolate;

    fn vertex(&self, vertex: &Vertex<Self::Varying>) -> ClipVertex<Self::Varying>;
    fn fragment(&self, varying: &Self::Varying) -> Option<Color>;
}
