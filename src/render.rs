use crate::ray::Ray;
use crate::color::Color;
use crate::hit::{Hittable, HitRecord};
use crate::scene::Scene;
use crate::material::TextureType;
use rayon::prelude::*;

const SHADOW_BIAS: f64 = 1e-4;
const MAX_DEPTH: u32 = 5;

#[allow(dead_code)]
pub struct RenderOptions {
    pub reflections: bool,
    pub refractions: bool,
    pub textures: bool,
    pub particles: bool,
    pub fluids: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            reflections: false,
            refractions: false,
            textures: false,
            particles: false,
            fluids: false,
        }
    }
}

fn get_texture_color(rec: &HitRecord, opts: &RenderOptions) -> Color {
    if !opts.textures {
        return rec.material.color;
    }
    match rec.material.texture {
        TextureType::Solid => rec.material.color,
        TextureType::Checkerboard(scale, c1, c2) => {
            let p = rec.point;
            let pattern = ((p.x * scale).floor() as i32
                + (p.y * scale).floor() as i32
                + (p.z * scale).floor() as i32)
                % 2;
            if pattern == 0 { c1 } else { c2 }
        }
    }
}

fn ray_color(ray: &Ray, scene: &Scene, opts: &RenderOptions, depth: u32) -> Color {
    if depth == 0 {
        return Color::zero();
    }

    if let Some(rec) = scene.objects.hit(ray, SHADOW_BIAS, f64::INFINITY) {
        let base_color = get_texture_color(&rec, opts);
        let mat = &rec.material;

        // Ambient
        let mut final_color = base_color * mat.ambient * scene.ambient_intensity;

        // Lighting (diffuse + specular)
        for light in &scene.lights {
            let light_dir = (light.position - rec.point).normalize();
            let light_dist = (light.position - rec.point).length();

            // Shadow check
            let shadow_ray = Ray::new(rec.point + rec.normal * SHADOW_BIAS, light_dir);
            if scene.objects.hit(&shadow_ray, SHADOW_BIAS, light_dist).is_some() {
                continue; // In shadow
            }

            // Diffuse (Lambertian)
            let n_dot_l = rec.normal.dot(light_dir).max(0.0);
            let diffuse = base_color * mat.diffuse * n_dot_l * light.intensity;

            // Specular (Blinn-Phong)
            let view_dir = (-ray.direction).normalize();
            let half_dir = (light_dir + view_dir).normalize();
            let spec_angle = rec.normal.dot(half_dir).max(0.0);
            let specular = light.color * mat.specular * spec_angle.powf(mat.shininess) * light.intensity;

            final_color = final_color + (diffuse + specular) * light.color;
        }

        // Reflection
        if opts.reflections && mat.reflectivity > 0.0 && depth > 1 {
            let reflected_dir = ray.direction.reflect(rec.normal);
            let reflected_ray = Ray::new(rec.point + rec.normal * SHADOW_BIAS, reflected_dir);
            let reflected_color = ray_color(&reflected_ray, scene, opts, depth - 1);
            final_color = final_color * (1.0 - mat.reflectivity) + reflected_color * mat.reflectivity;
        }

        // Refraction
        if opts.refractions && mat.transparency > 0.0 && depth > 1 {
            let eta_ratio = if rec.front_face {
                1.0 / mat.refractive_index
            } else {
                mat.refractive_index
            };
            if let Some(refracted_dir) = ray.direction.normalize().refract(rec.normal, eta_ratio) {
                let refracted_ray = Ray::new(rec.point - rec.normal * SHADOW_BIAS, refracted_dir);
                let refracted_color = ray_color(&refracted_ray, scene, opts, depth - 1);
                final_color = final_color * (1.0 - mat.transparency) + refracted_color * mat.transparency;
            }
        }

        final_color
    } else {
        // Sky gradient: blend from background color (top) to white-ish at horizon
        let t = 0.5 * (ray.direction.normalize().y + 1.0); // 0.0 at bottom, 1.0 at top
        let horizon = Color::rgb(0.8, 0.85, 0.9); // light haze near horizon
        horizon * (1.0 - t) + scene.background * t
    }
}

pub fn render(scene: &Scene, width: usize, height: usize, opts: &RenderOptions) -> Vec<Color> {
    let total = width * height;
    let pixels: Vec<Color> = (0..total)
        .into_par_iter()
        .map(|idx| {
            let x = idx % width;
            let y = idx / width;
            let u = x as f64 / (width - 1) as f64;
            let v = 1.0 - (y as f64 / (height - 1) as f64); // Flip Y for PPM (top-down)
            let ray = scene.camera.get_ray(u, v);
            ray_color(&ray, scene, opts, MAX_DEPTH)
        })
        .collect();

    // Progress on stderr
    eprintln!("Render complete: {}x{}", width, height);
    pixels
}
