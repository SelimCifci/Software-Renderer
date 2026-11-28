use crate::framebuffer::Framebuffer;

pub struct Renderer {
    wo_ccw: bool,
}

impl Renderer {
    pub fn new(wo_ccw: bool) -> Self {
        Self { wo_ccw }
    }

    pub fn draw_triangle(
        &self,
        framebuffer: &mut Framebuffer,
        a: (isize, isize),
        b: (isize, isize),
        c: (isize, isize),
        color: u32,
    ) {
        fn edge(a: (isize, isize), b: (isize, isize), p: (isize, isize)) -> isize {
            (p.0 - a.0) * (b.1 - a.1) - (p.1 - a.1) * (b.0 - a.0)
        }

        let area = edge(a, b, c);
        if (self.wo_ccw && area <= 0) || (!self.wo_ccw && area >= 0) {
            return;
        }
        let mut b = b;
        let mut c = c;
        if !self.wo_ccw {
            std::mem::swap(&mut b, &mut c);
        }

        let min_x = a.0.min(b.0).min(c.0).max(0);
        let max_x =
            a.0.max(b.0)
                .max(c.0)
                .min(framebuffer.get_width() as isize - 1);
        let min_y = a.1.min(b.1).min(c.1).max(0);
        let max_y =
            a.1.max(b.1)
                .max(c.1)
                .min(framebuffer.get_height() as isize - 1);

        // Per-pixel step deltas: +1 in x adds (b.y - a.y), +1 in y adds (a.x - b.x)
        let (step_x0, step_y0) = (b.1 - a.1, a.0 - b.0);
        let (step_x1, step_y1) = (c.1 - b.1, b.0 - c.0);
        let (step_x2, step_y2) = (a.1 - c.1, c.0 - a.0);

        let start = (min_x, min_y);
        let mut row_e0 = edge(a, b, start);
        let mut row_e1 = edge(b, c, start);
        let mut row_e2 = edge(c, a, start);

        for y in min_y..=max_y {
            let (mut e0, mut e1, mut e2) = (row_e0, row_e1, row_e2);

            for x in min_x..=max_x {
                if (e0 | e1 | e2) >= 0 {
                    framebuffer.draw_pixel(x as usize, y as usize, color);
                }
                e0 += step_x0;
                e1 += step_x1;
                e2 += step_x2;
            }

            row_e0 += step_y0;
            row_e1 += step_y1;
            row_e2 += step_y2;
        }
    }
}
