use std::mem::swap;

use glam::{Vec2, Vec3, Vec3Swizzles, Vec4};

use crate::{
    framebuffer::Framebuffer,
    shader::{ClipVertex, Interpolate, ScreenVertex, Shader, Vertex},
};

fn vertex_stage<S: Shader>(
    shader: &S,
    input: &[Vertex<S::Varying>],
    output: &mut Vec<ClipVertex<S::Varying>>,
) {
    output.clear();
    if input.is_empty() {
        return;
    }

    output.extend(input.iter().map(|v| shader.vertex(v)))
}
fn assembly_stage<'a, Varying>(
    indices: &[usize],
    input: &'a [ClipVertex<Varying>],
    output: &mut Vec<[&'a ClipVertex<Varying>; 3]>,
) {
    output.clear();
    if input.is_empty() {
        return;
    }

    output.extend(
        indices
            .chunks_exact(3)
            .map(|t| [&input[t[0]], &input[t[1]], &input[t[2]]]),
    );
}
#[derive(Clone, Copy)]
enum Plane {
    Near,
    Far,
    Left,
    Right,
    Bottom,
    Top,
}
impl Plane {
    const ALL: [Self; 6] = [
        Self::Near,
        Self::Far,
        Self::Left,
        Self::Right,
        Self::Bottom,
        Self::Top,
    ];

    fn bit(self) -> u8 {
        1 << (self as u8)
    }

    fn dist(self, pos: Vec4) -> f32 {
        match self {
            Self::Near => pos.w + pos.z,
            Self::Far => pos.w - pos.z,
            Self::Left => pos.w + pos.x,
            Self::Right => pos.w - pos.x,
            Self::Bottom => pos.w + pos.y,
            Self::Top => pos.w - pos.y,
        }
    }
}
fn clipping_stage<Varying: Clone + Interpolate>(
    width: f32,
    height: f32,
    input: &[[&ClipVertex<Varying>; 3]],
    output: &mut Vec<[ScreenVertex<Varying>; 3]>,
) {
    fn check_planes(pos: Vec4) -> u8 {
        let mut mask = 0;
        for p in Plane::ALL {
            if p.dist(pos) < 0.0 {
                mask |= p.bit();
            }
        }
        mask
    }
    fn to_screen(pos: Vec4, width: f32, height: f32) -> Vec3 {
        let ndc = pos.truncate() / pos.w;

        Vec3::new(
            (ndc.x + 1.0) * 0.5 * width,
            (1.0 - ndc.y) * 0.5 * height,
            ndc.z,
        )
    }

    output.clear();
    if input.is_empty() {
        return;
    }

    let mut poly = Vec::with_capacity(9);
    let mut scratch = Vec::with_capacity(9);

    for t in input {
        let c0 = check_planes(t[0].pos);
        let c1 = check_planes(t[1].pos);
        let c2 = check_planes(t[2].pos);
        let any_out = c0 | c1 | c2;
        let all_out = c0 & c1 & c2;

        if any_out == 0 {
            output.push([
                ScreenVertex {
                    pos: to_screen(t[0].pos, width, height),
                    varying: t[0].varying.clone(),
                    inv_w: 1.0 / t[0].pos.w,
                },
                ScreenVertex {
                    pos: to_screen(t[1].pos, width, height),
                    varying: t[1].varying.clone(),
                    inv_w: 1.0 / t[1].pos.w,
                },
                ScreenVertex {
                    pos: to_screen(t[2].pos, width, height),
                    varying: t[2].varying.clone(),
                    inv_w: 1.0 / t[2].pos.w,
                },
            ]);
        } else if all_out != 0 {
            continue;
        } else {
            poly.clear();
            poly.push(t[0].clone());
            poly.push(t[1].clone());
            poly.push(t[2].clone());

            for p in Plane::ALL {
                if (any_out & p.bit()) == 0 {
                    continue;
                }

                scratch.clear();
                let mut prev = &poly[poly.len() - 1];
                let mut d_prev = p.dist(prev.pos);

                for curr in &poly {
                    let d_curr = p.dist(curr.pos);
                    let prev_in = d_prev >= 0.0;
                    let curr_in = d_curr >= 0.0;

                    if prev_in != curr_in {
                        let frac = (d_prev / (d_prev - d_curr)).clamp(0.0, 1.0);
                        scratch.push(ClipVertex {
                            pos: prev.pos.lerp(curr.pos, frac),
                            varying: Varying::lerp(&prev.varying, &curr.varying, frac),
                        });
                    }
                    if curr_in {
                        scratch.push(curr.clone());
                    }

                    prev = curr;
                    d_prev = d_curr;
                }

                swap(&mut poly, &mut scratch);
                if poly.len() < 3 {
                    break;
                }
            }

            if poly.len() >= 3 {
                for i in 1..poly.len() - 1 {
                    output.push([
                        ScreenVertex {
                            pos: to_screen(poly[0].pos, width, height),
                            varying: poly[0].varying.clone(),
                            inv_w: 1.0 / poly[0].pos.w,
                        },
                        ScreenVertex {
                            pos: to_screen(poly[i].pos, width, height),
                            varying: poly[i].varying.clone(),
                            inv_w: 1.0 / poly[i].pos.w,
                        },
                        ScreenVertex {
                            pos: to_screen(poly[i + 1].pos, width, height),
                            varying: poly[i + 1].varying.clone(),
                            inv_w: 1.0 / poly[i + 1].pos.w,
                        },
                    ]);
                }
            }
        }
    }
}

pub struct Pipeline;
impl Pipeline {
    pub fn new() -> Self {
        Self {}
    }

    fn rasterize<S: Shader>(
        &self,
        framebuffer: &mut Framebuffer,
        shader: &S,
        triangles: &[[ScreenVertex<S::Varying>; 3]],
    ) {
        fn det(a: Vec2, b: Vec2, p: Vec2) -> f32 {
            (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
        }
        fn is_top_left(a: Vec2, b: Vec2) -> bool {
            let edge = b - a;
            edge.y > 0.0 || (edge.y == 0.0 && edge.x < 0.0)
        }

        let width = framebuffer.width() as f32;
        let height = framebuffer.height() as f32;

        for t in triangles {
            let v0 = t[0].pos.xy();
            let v1 = t[1].pos.xy();
            let v2 = t[2].pos.xy();

            let area = det(v0, v1, v2);
            if area <= 0.0 {
                continue;
            }

            let tl0 = is_top_left(v0, v1);
            let tl1 = is_top_left(v1, v2);
            let tl2 = is_top_left(v2, v0);

            let min_x = v0.x.min(v1.x).min(v2.x).floor().clamp(0.0, width) as usize;
            let max_x = v0.x.max(v1.x).max(v2.x).ceil().clamp(0.0, width) as usize;
            let min_y = v0.y.min(v1.y).min(v2.y).floor().clamp(0.0, height) as usize;
            let max_y = v0.y.max(v1.y).max(v2.y).ceil().clamp(0.0, height) as usize;

            let (dx0, dy0) = (v1.y - v0.y, v0.x - v1.x);
            let (dx1, dy1) = (v2.y - v1.y, v1.x - v2.x);
            let (dx2, dy2) = (v0.y - v2.y, v2.x - v0.x);

            let p0 = Vec2::new(min_x as f32 + 0.5, min_y as f32 + 0.5);
            let mut row_e0 = det(v0, v1, p0);
            let mut row_e1 = det(v1, v2, p0);
            let mut row_e2 = det(v2, v0, p0);

            for y in min_y..max_y {
                let mut e0 = row_e0;
                let mut e1 = row_e1;
                let mut e2 = row_e2;

                for x in min_x..max_x {
                    if (if tl0 { e0 >= 0.0 } else { e0 > 0.0 })
                        && (if tl1 { e1 >= 0.0 } else { e1 > 0.0 })
                        && (if tl2 { e2 >= 0.0 } else { e2 > 0.0 })
                    {
                        let inv_area = 1.0 / area;
                        let w0 = e1 * inv_area;
                        let w1 = e2 * inv_area;
                        let w2 = e0 * inv_area;
                        let z = t[0].pos.z * w0 + t[1].pos.z * w1 + t[2].pos.z * w2;

                        if framebuffer.test_z((x, y), z) {
                            let pw0 = w0 * t[0].inv_w;
                            let pw1 = w1 * t[1].inv_w;
                            let pw2 = w2 * t[2].inv_w;
                            let inv_pw_sum = 1.0 / (pw0 + pw1 + pw2);

                            let varying = Interpolate::bary(
                                &t[0].varying,
                                &t[1].varying,
                                &t[2].varying,
                                [pw0 * inv_pw_sum, pw1 * inv_pw_sum, pw2 * inv_pw_sum],
                            );

                            if let Some(color) = shader.fragment(&varying) {
                                framebuffer.set_pixel((x, y), z, color.into());
                            }
                        }
                    }

                    e0 += dx0;
                    e1 += dx1;
                    e2 += dx2;
                }

                row_e0 += dy0;
                row_e1 += dy1;
                row_e2 += dy2;
            }
        }
    }
    pub fn draw<S: Shader>(
        &self,
        framebuffer: &mut Framebuffer,
        shader: &S,
        vertices: &[Vertex<S::Varying>],
        indices: &[usize],
    ) {
        let mut clip_vertices = Vec::new();
        let mut clip_triangles = Vec::new();
        let mut screen_triangles = Vec::new();

        vertex_stage(shader, &vertices, &mut clip_vertices);
        assembly_stage(indices, &clip_vertices, &mut clip_triangles);
        clipping_stage(
            framebuffer.width() as f32,
            framebuffer.height() as f32,
            &clip_triangles,
            &mut screen_triangles,
        );
        self.rasterize(framebuffer, shader, &screen_triangles);
    }
}
