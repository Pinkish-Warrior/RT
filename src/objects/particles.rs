use crate::vec3::Vec3;
use crate::color::Color;
use crate::material::Material;
use crate::objects::sphere::Sphere;
use crate::hit::HittableList;

/// Add a cluster of small glowing particle spheres to the scene.
pub fn add_particles(objects: &mut HittableList) {
    let particles: Vec<(Vec3, f64, Color)> = vec![
        // Warm sparks near the sphere (front-left area)
        (Vec3::new(-0.8, 0.6, -1.5), 0.04, Color::rgb(1.0, 0.6, 0.1)),
        (Vec3::new(-1.0, 0.8, -1.8), 0.03, Color::rgb(1.0, 0.4, 0.1)),
        (Vec3::new(-0.6, 0.4, -1.3), 0.05, Color::rgb(1.0, 0.8, 0.2)),
        (Vec3::new(-1.4, 0.3, -1.6), 0.03, Color::rgb(1.0, 0.5, 0.0)),
        (Vec3::new(-0.9, 1.0, -2.0), 0.04, Color::rgb(1.0, 0.7, 0.3)),
        // Cool particles near the cube (front-right area)
        (Vec3::new(1.0, 0.9, -2.0), 0.04, Color::rgb(0.3, 0.6, 1.0)),
        (Vec3::new(1.5, 0.7, -2.3), 0.03, Color::rgb(0.2, 0.5, 1.0)),
        (Vec3::new(0.8, 1.1, -2.6), 0.05, Color::rgb(0.4, 0.7, 1.0)),
        (Vec3::new(1.3, 0.5, -1.8), 0.03, Color::rgb(0.1, 0.4, 0.9)),
        // Green particles near the cylinder (back-center)
        (Vec3::new(0.3, 1.2, -3.0), 0.04, Color::rgb(0.2, 1.0, 0.4)),
        (Vec3::new(-0.2, 1.4, -3.2), 0.03, Color::rgb(0.3, 1.0, 0.5)),
        (Vec3::new(0.1, 0.9, -3.4), 0.05, Color::rgb(0.1, 0.9, 0.3)),
        // White sparkles scattered higher up
        (Vec3::new(0.0, 1.6, -2.5), 0.02, Color::rgb(1.0, 1.0, 1.0)),
        (Vec3::new(-0.5, 1.8, -2.8), 0.02, Color::rgb(1.0, 1.0, 0.9)),
        (Vec3::new(0.7, 1.5, -2.2), 0.02, Color::rgb(0.9, 1.0, 1.0)),
    ];

    for (pos, radius, color) in particles {
        // Emissive-looking material: high ambient so it glows even without direct light
        let mat = Material::new(color)
            .with_ambient(0.9)
            .with_diffuse(0.3)
            .with_specular(0.8, 128.0);
        objects.add(Box::new(Sphere::new(pos, radius, mat)));
    }
}
