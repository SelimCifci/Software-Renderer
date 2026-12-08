mod camera;
mod color;
mod framebuffer;
mod pipeline;
mod shader;
mod texture;

use glam::{EulerRot, Mat4, Quat, Vec2, Vec3, camera::lh::proj::opengl};
use minifb::{Key, Window, WindowOptions};

use crate::{
    camera::Camera,
    color::Color,
    framebuffer::Framebuffer,
    pipeline::Pipeline,
    shader::{ClipVertex, Shader, Vertex},
    texture::Texture,
};

const WIDTH: usize = 600;
const HEIGHT: usize = 400;
const FPS: usize = 60;

struct BasicShader {
    mvp: Mat4,
    texture: Texture,
}
impl Shader for BasicShader {
    type Varying = Vec2;

    fn vertex(&self, vertex: &Vertex<Self::Varying>) -> ClipVertex<Self::Varying> {
        let pos = self.mvp * vertex.pos.extend(1.0);
        ClipVertex {
            pos,
            varying: vertex.varying,
        }
    }
    fn fragment(&self, varying: &Self::Varying) -> Option<Color> {
        Some(self.texture.at_f32(varying.x, varying.y))
    }
}

fn main() {
    let vertices = vec![
        // Front face (z = -0.5)
        Vertex {
            pos: Vec3::new(-0.5, 0.5, -0.5),
            varying: Vec2::new(0.0, 1.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, -0.5, -0.5),
            varying: Vec2::new(0.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, -0.5, -0.5),
            varying: Vec2::new(1.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, 0.5, -0.5),
            varying: Vec2::new(1.0, 1.0),
        },
        // Back face (z = 0.5)
        Vertex {
            pos: Vec3::new(0.5, 0.5, 0.5),
            varying: Vec2::new(0.0, 1.0),
        },
        Vertex {
            pos: Vec3::new(0.5, -0.5, 0.5),
            varying: Vec2::new(0.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, -0.5, 0.5),
            varying: Vec2::new(1.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, 0.5, 0.5),
            varying: Vec2::new(1.0, 1.0),
        },
        // Left face (x = -0.5)
        Vertex {
            pos: Vec3::new(-0.5, 0.5, 0.5),
            varying: Vec2::new(0.0, 1.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, -0.5, 0.5),
            varying: Vec2::new(0.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, -0.5, -0.5),
            varying: Vec2::new(1.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, 0.5, -0.5),
            varying: Vec2::new(1.0, 1.0),
        },
        // Right face (x = 0.5)
        Vertex {
            pos: Vec3::new(0.5, 0.5, -0.5),
            varying: Vec2::new(0.0, 1.0),
        },
        Vertex {
            pos: Vec3::new(0.5, -0.5, -0.5),
            varying: Vec2::new(0.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, -0.5, 0.5),
            varying: Vec2::new(1.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, 0.5, 0.5),
            varying: Vec2::new(1.0, 1.0),
        },
        // Top face (y = 0.5)
        Vertex {
            pos: Vec3::new(-0.5, 0.5, 0.5),
            varying: Vec2::new(0.0, 1.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, 0.5, -0.5),
            varying: Vec2::new(0.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, 0.5, -0.5),
            varying: Vec2::new(1.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, 0.5, 0.5),
            varying: Vec2::new(1.0, 1.0),
        },
        // Bottom face (y = -0.5)
        Vertex {
            pos: Vec3::new(-0.5, -0.5, -0.5),
            varying: Vec2::new(0.0, 1.0),
        },
        Vertex {
            pos: Vec3::new(-0.5, -0.5, 0.5),
            varying: Vec2::new(0.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, -0.5, 0.5),
            varying: Vec2::new(1.0, 0.0),
        },
        Vertex {
            pos: Vec3::new(0.5, -0.5, -0.5),
            varying: Vec2::new(1.0, 1.0),
        },
    ];
    let indices = vec![
        0, 1, 2, 2, 3, 0, // Front
        4, 5, 6, 6, 7, 4, // Back
        8, 9, 10, 10, 11, 8, // Left
        12, 13, 14, 14, 15, 12, // Right
        16, 17, 18, 18, 19, 16, // Top
        20, 21, 22, 22, 23, 20, // Bottom
    ];

    let mut window = Window::new("Software Renderer", WIDTH, HEIGHT, WindowOptions::default())
        .unwrap_or_else(|e| {
            panic!("{}", e);
        });
    window.set_target_fps(FPS);

    let mut framebuffer = Framebuffer::new(Color::new(0.1, 0.1, 0.1), WIDTH, HEIGHT);
    let mut shader = BasicShader {
        mvp: Mat4::IDENTITY,
        texture: Texture::from_file("assets/container.png").expect("Failed to load texture"),
    };
    let pipeline = Pipeline::new();
    let mut camera = Camera::new(0.1, 1.5);
    let mut angle: f32 = 0.0;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        for key in window.get_keys() {
            match key {
                Key::W => camera.move_by(Vec3::new(0.0, 0.0, 1.0)),
                Key::S => camera.move_by(Vec3::new(0.0, 0.0, -1.0)),
                Key::A => camera.move_by(Vec3::new(-1.0, 0.0, 0.0)),
                Key::D => camera.move_by(Vec3::new(1.0, 0.0, 0.0)),
                Key::Space => camera.move_by(Vec3::new(0.0, 1.0, 0.0)),
                Key::LeftCtrl => camera.move_by(Vec3::new(0.0, -1.0, 0.0)),
                Key::Up => camera.rotate_by(Vec3::new(1.0, 0.0, 0.0)),
                Key::Down => camera.rotate_by(Vec3::new(-1.0, 0.0, 0.0)),
                Key::Left => camera.rotate_by(Vec3::new(0.0, 1.0, 0.0)),
                Key::Right => camera.rotate_by(Vec3::new(0.0, -1.0, 0.0)),
                _ => (),
            }
        }

        framebuffer.clear();

        angle += 0.01;

        let model = Mat4::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 1.0),
            Quat::from_euler(EulerRot::XYZ, angle, angle / 2.0, 0.0),
            Vec3::new(0.0, 0.0, 3.0),
        );
        let view = camera.view_matrix();
        let proj = opengl::perspective(
            45.0_f32.to_radians(),
            framebuffer.width() as f32 / framebuffer.height() as f32,
            0.1,
            10.0,
        );

        shader.mvp = proj * view * model;

        pipeline.draw(&mut framebuffer, &shader, &vertices, &indices);

        window
            .update_with_buffer(
                framebuffer.c_buffer(),
                framebuffer.width(),
                framebuffer.height(),
            )
            .unwrap();
    }
}
