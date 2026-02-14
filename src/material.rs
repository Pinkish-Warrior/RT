use crate::color::Color;

#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub color: Color,
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
    pub reflectivity: f64,
    pub transparency: f64,
    pub refractive_index: f64,
    pub texture: TextureType,
}

#[derive(Debug, Clone, Copy)]
pub enum TextureType {
    Solid,
    Checkerboard(f64, Color, Color), // scale, color1, color2
}

impl Material {
    pub fn new(color: Color) -> Self {
        Self {
            color,
            ambient: 0.1,
            diffuse: 0.7,
            specular: 0.3,
            shininess: 32.0,
            reflectivity: 0.0,
            transparency: 0.0,
            refractive_index: 1.5,
            texture: TextureType::Solid,
        }
    }

    pub fn with_reflectivity(mut self, r: f64) -> Self {
        self.reflectivity = r;
        self
    }

    pub fn with_transparency(mut self, t: f64, ior: f64) -> Self {
        self.transparency = t;
        self.refractive_index = ior;
        self
    }

    pub fn with_checkerboard(mut self, scale: f64, c1: Color, c2: Color) -> Self {
        self.texture = TextureType::Checkerboard(scale, c1, c2);
        self
    }

    pub fn with_specular(mut self, spec: f64, shininess: f64) -> Self {
        self.specular = spec;
        self.shininess = shininess;
        self
    }

    pub fn with_ambient(mut self, a: f64) -> Self {
        self.ambient = a;
        self
    }

    pub fn with_diffuse(mut self, d: f64) -> Self {
        self.diffuse = d;
        self
    }
}
