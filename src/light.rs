use crate::vec3::Vec3;
use crate::color::Color;

#[derive(Debug, Clone, Copy)]
pub struct PointLight {
    pub position: Vec3,
    pub intensity: f64,
    pub color: Color,
}

impl PointLight {
    pub fn new(position: Vec3, intensity: f64, color: Color) -> Self {
        Self { position, intensity, color }
    }
}
