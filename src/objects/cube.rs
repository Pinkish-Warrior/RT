use crate::vec3::Vec3;
use crate::ray::Ray;
use crate::hit::{HitRecord, Hittable};
use crate::material::Material;

pub struct Cube {
    pub min: Vec3,
    pub max: Vec3,
    pub material: Material,
}

impl Cube {
    pub fn new(center: Vec3, size: f64, material: Material) -> Self {
        let half = size / 2.0;
        Self {
            min: Vec3::new(center.x - half, center.y - half, center.z - half),
            max: Vec3::new(center.x + half, center.y + half, center.z + half),
            material,
        }
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let inv_d = Vec3::new(1.0 / ray.direction.x, 1.0 / ray.direction.y, 1.0 / ray.direction.z);

        let t0x = (self.min.x - ray.origin.x) * inv_d.x;
        let t1x = (self.max.x - ray.origin.x) * inv_d.x;
        let t0y = (self.min.y - ray.origin.y) * inv_d.y;
        let t1y = (self.max.y - ray.origin.y) * inv_d.y;
        let t0z = (self.min.z - ray.origin.z) * inv_d.z;
        let t1z = (self.max.z - ray.origin.z) * inv_d.z;

        let tx_min = t0x.min(t1x);
        let tx_max = t0x.max(t1x);
        let ty_min = t0y.min(t1y);
        let ty_max = t0y.max(t1y);
        let tz_min = t0z.min(t1z);
        let tz_max = t0z.max(t1z);

        let t_enter = tx_min.max(ty_min).max(tz_min);
        let t_exit = tx_max.min(ty_max).min(tz_max);

        if t_enter > t_exit || t_exit < t_min {
            return None;
        }

        let t = if t_enter >= t_min { t_enter } else { t_exit };
        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.at(t);
        let center = (self.min + self.max) / 2.0;
        let half_size = (self.max - self.min) / 2.0;
        let d = (point - center);
        let bias = 1.0001;

        // Determine which face was hit based on which component is closest to the surface
        let normal = if (d.x / half_size.x).abs() > (d.y / half_size.y).abs()
            && (d.x / half_size.x).abs() > (d.z / half_size.z).abs()
        {
            Vec3::new(d.x.signum(), 0.0, 0.0)
        } else if (d.y / half_size.y).abs() > (d.z / half_size.z).abs() {
            Vec3::new(0.0, d.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, d.z.signum())
        };

        Some(HitRecord::new(ray, t, normal, self.material))
    }
}
