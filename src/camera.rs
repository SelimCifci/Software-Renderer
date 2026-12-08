use glam::{EulerRot, Mat4, Quat, Vec3};

pub struct Camera {
    pos: Vec3,
    rot: Vec3,
    speed: f32,
    sens: f32,
}
impl Camera {
    pub fn new(speed: f32, sens: f32) -> Self {
        Self {
            pos: Vec3::ZERO,
            rot: Vec3::ZERO,
            speed,
            sens,
        }
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::from_quat(Quat::from_euler(
            EulerRot::XYZ,
            self.rot.x.clamp(-90.0, 90.0).to_radians(),
            self.rot.y.to_radians(),
            self.rot.z.to_radians(),
        )) * Mat4::from_translation(-self.pos)
    }

    pub fn reset(&mut self) {
        self.pos = Vec3::ZERO;
        self.rot = Vec3::ZERO;
    }
    pub fn move_by(&mut self, pos: Vec3) {
        self.pos += pos * self.speed;
    }
    pub fn rotate_by(&mut self, rot: Vec3) {
        self.rot += rot * self.sens;
    }
    pub fn set_pos(&mut self, pos: Vec3) {
        self.pos = pos;
    }
    pub fn set_rot(&mut self, rot: Vec3) {
        self.rot = rot;
    }
}
