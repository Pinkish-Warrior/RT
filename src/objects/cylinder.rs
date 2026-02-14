use crate::vec3::Vec3;
use crate::ray::Ray;
use crate::hit::{HitRecord, Hittable};
use crate::material::Material;

pub struct Cylinder {
    pub center: Vec3,   // center of the base
    pub axis: Vec3,     // normalized axis direction
    pub radius: f64,
    pub height: f64,
    pub material: Material,
}

impl Cylinder {
    pub fn new(center: Vec3, axis: Vec3, radius: f64, height: f64, material: Material) -> Self {
        Self {
            center,
            axis: axis.normalize(),
            radius,
            height,
            material,
        }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest: Option<HitRecord> = None;
        let mut best_t = t_max;

        // Body intersection
        // Project ray onto plane perpendicular to axis
        let d = ray.direction;
        let o = ray.origin - self.center;
        let axis = self.axis;

        let d_proj = d - axis * d.dot(axis);
        let o_proj = o - axis * o.dot(axis);

        let a = d_proj.dot(d_proj);
        let b = 2.0 * o_proj.dot(d_proj);
        let c = o_proj.dot(o_proj) - self.radius * self.radius;

        let discriminant = b * b - 4.0 * a * c;
        if discriminant >= 0.0 {
            let sqrtd = discriminant.sqrt();
            for sign in [-1.0, 1.0] {
                let t = (-b + sign * sqrtd) / (2.0 * a);
                if t >= t_min && t < best_t {
                    let point = ray.at(t);
                    let proj = (point - self.center).dot(axis);
                    if proj >= 0.0 && proj <= self.height {
                        let axis_point = self.center + axis * proj;
                        let outward_normal = (point - axis_point) / self.radius;
                        let rec = HitRecord::new(ray, t, outward_normal, self.material);
                        best_t = t;
                        closest = Some(rec);
                    }
                }
            }
        }

        // Cap intersections (top and bottom disks)
        for cap_h in [0.0, self.height] {
            let cap_center = self.center + axis * cap_h;
            let denom = d.dot(axis);
            if denom.abs() > 1e-8 {
                let t = (cap_center - ray.origin).dot(axis) / denom;
                if t >= t_min && t < best_t {
                    let point = ray.at(t);
                    let dist = (point - cap_center).length();
                    if dist <= self.radius {
                        let normal = if cap_h > 0.0 { axis } else { -axis };
                        let rec = HitRecord::new(ray, t, normal, self.material);
                        best_t = t;
                        closest = Some(rec);
                    }
                }
            }
        }

        closest
    }
}
