use minifb::{Key, Window, WindowOptions};

mod color;
use color::Color;
mod framebuffer;
use framebuffer::Framebuffer;
mod renderer;
use renderer::Renderer;

const WIDTH: usize = 600;
const HEIGHT: usize = 400;

fn main() {
    let mut window =
        Window::new("Software Renderer", WIDTH, HEIGHT, WindowOptions::default()).unwrap();
    let mut framebuffer = Framebuffer::new(WIDTH, HEIGHT, Color::new(0.2, 0.3, 0.4).into());
    let renderer = Renderer::new(false);

    while !window.is_key_down(Key::Escape) && window.is_open() {
        framebuffer.clear_c_buffer();
        framebuffer.clear_z_buffer();

        renderer.draw_triangle(
            &mut framebuffer,
            (30, 30),
            (230, 100),
            (30, 230),
            
            Color::new(1.0, 1.0, 1.0).into(),
        );

        window
            .update_with_buffer(
                framebuffer.get_c_buffer(),
                framebuffer.get_width(),
                framebuffer.get_height(),
            )
            .unwrap();
    }
}
