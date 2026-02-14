use crate::vec3::Vec3;

pub type Color = Vec3;

impl Color {
    pub fn rgb(r: f64, g: f64, b: f64) -> Self {
        Vec3::new(r, g, b)
    }

    pub fn to_ppm(self) -> (u8, u8, u8) {
        let r = (self.x.clamp(0.0, 1.0) * 255.0) as u8;
        let g = (self.y.clamp(0.0, 1.0) * 255.0) as u8;
        let b = (self.z.clamp(0.0, 1.0) * 255.0) as u8;
        (r, g, b)
    }
}
