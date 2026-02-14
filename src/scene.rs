use crate::color::Color;
use crate::light::PointLight;
use crate::hit::HittableList;
use crate::camera::Camera;

pub struct Scene {
    pub objects: HittableList,
    pub lights: Vec<PointLight>,
    pub background: Color,
    pub ambient_intensity: f64,
    pub camera: Camera,
}
