use crate::vec3::Vec3;
use crate::ray::Ray;
use crate::hit::{HitRecord, Hittable};
use crate::material::Material;

/// A horizontal fluid slab — a thin refractive volume between two Y planes,
/// bounded in X and Z to form a rectangular pool.
pub struct FluidSlab {
    pub y_top: f64,
    pub y_bottom: f64,
    pub x_min: f64,
    pub x_max: f64,
    pub z_min: f64,
    pub z_max: f64,
    pub material: Material,
}

impl FluidSlab {
    pub fn new(y_top: f64, thickness: f64, x_min: f64, x_max: f64, z_min: f64, z_max: f64, material: Material) -> Self {
        Self {
            y_top,
            y_bottom: y_top - thickness,
            x_min,
            x_max,
            z_min,
            z_max,
            material,
        }
    }

    fn in_bounds(&self, x: f64, z: f64) -> bool {
        x >= self.x_min && x <= self.x_max && z >= self.z_min && z <= self.z_max
    }
}

impl Hittable for FluidSlab {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest_t = t_max;
        let mut best: Option<HitRecord> = None;

        // Check top plane (y = y_top, normal pointing up)
        let denom_top = Vec3::new(0.0, 1.0, 0.0).dot(ray.direction);
        if denom_top.abs() > 1e-8 {
            let t = (self.y_top - ray.origin.y) / ray.direction.y;
            if t >= t_min && t < closest_t {
                let p = ray.at(t);
                if self.in_bounds(p.x, p.z) {
                    closest_t = t;
                    best = Some(HitRecord::new(ray, t, Vec3::new(0.0, 1.0, 0.0), self.material));
                }
            }
        }

        // Check bottom plane (y = y_bottom, normal pointing down)
        let denom_bot = Vec3::new(0.0, -1.0, 0.0).dot(ray.direction);
        if denom_bot.abs() > 1e-8 {
            let t = (self.y_bottom - ray.origin.y) / ray.direction.y;
            if t >= t_min && t < closest_t {
                let p = ray.at(t);
                if self.in_bounds(p.x, p.z) {
                    closest_t = t;
                    best = Some(HitRecord::new(ray, t, Vec3::new(0.0, -1.0, 0.0), self.material));
                }
            }
        }

        // Check four side walls
        let sides: [(f64, f64, Vec3); 4] = [
            (self.x_min, ray.origin.x, Vec3::new(-1.0, 0.0, 0.0)), // left
            (self.x_max, ray.origin.x, Vec3::new(1.0, 0.0, 0.0)),  // right
            (self.z_min, ray.origin.z, Vec3::new(0.0, 0.0, -1.0)), // front
            (self.z_max, ray.origin.z, Vec3::new(0.0, 0.0, 1.0)),  // back
        ];

        for (i, &(plane_val, origin_comp, normal)) in sides.iter().enumerate() {
            let dir_comp = if i < 2 { ray.direction.x } else { ray.direction.z };
            if dir_comp.abs() < 1e-8 {
                continue;
            }
            let t = (plane_val - origin_comp) / dir_comp;
            if t >= t_min && t < closest_t {
                let p = ray.at(t);
                if p.y >= self.y_bottom && p.y <= self.y_top {
                    let in_xz = if i < 2 {
                        p.z >= self.z_min && p.z <= self.z_max
                    } else {
                        p.x >= self.x_min && p.x <= self.x_max
                    };
                    if in_xz {
                        closest_t = t;
                        best = Some(HitRecord::new(ray, t, normal, self.material));
                    }
                }
            }
        }

        best
    }
}
