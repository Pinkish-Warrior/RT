use crate::vec3::Vec3;
use crate::color::Color;
use crate::camera::Camera;
use crate::light::PointLight;
use crate::material::Material;
use crate::hit::HittableList;
use crate::scene::Scene;
use crate::objects::sphere::Sphere;
use crate::objects::plane::Plane;
use crate::objects::cube::Cube;
use crate::objects::cylinder::Cylinder;
use crate::objects::particles::add_particles;
use crate::objects::fluid::FluidSlab;

pub fn scene1(aspect_ratio: f64) -> Scene {
    // Scene 1: Single sphere with bright lighting
    let mut objects = HittableList::new();

    let sphere_mat = Material::new(Color::rgb(0.8, 0.2, 0.2))
        .with_specular(0.5, 64.0);
    objects.add(Box::new(Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5, sphere_mat)));

    // Ground plane
    let ground_mat = Material::new(Color::rgb(0.5, 0.5, 0.5));
    objects.add(Box::new(Plane::new(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_mat,
    )));

    let lights = vec![
        PointLight::new(Vec3::new(2.0, 3.0, 1.0), 1.0, Color::rgb(1.0, 1.0, 1.0)),
    ];

    let camera = Camera::new(
        Vec3::new(0.0, 0.5, 2.0),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        aspect_ratio,
    );

    Scene {
        objects,
        lights,
        background: Color::rgb(0.4, 0.6, 0.8),
        ambient_intensity: 1.0,
        camera,
    }
}

pub fn scene2(aspect_ratio: f64) -> Scene {
    // Scene 2: Flat plane and cube with LOWER brightness
    let mut objects = HittableList::new();

    let cube_mat = Material::new(Color::rgb(0.2, 0.6, 0.3))
        .with_specular(0.3, 32.0);
    objects.add(Box::new(Cube::new(Vec3::new(0.0, 0.0, -2.0), 1.0, cube_mat)));

    let plane_mat = Material::new(Color::rgb(0.6, 0.6, 0.6))
        .with_diffuse(0.8);
    objects.add(Box::new(Plane::new(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        plane_mat,
    )));

    // Lower brightness than scene 1
    let lights = vec![
        PointLight::new(Vec3::new(2.0, 3.0, 1.0), 0.5, Color::rgb(1.0, 1.0, 1.0)),
    ];

    let camera = Camera::new(
        Vec3::new(1.5, 1.5, 2.0),
        Vec3::new(0.0, 0.0, -2.0),
        Vec3::new(0.0, 1.0, 0.0),
        50.0,
        aspect_ratio,
    );

    Scene {
        objects,
        lights,
        background: Color::rgb(0.2, 0.3, 0.4),
        ambient_intensity: 0.6,
        camera,
    }
}

pub fn scene3(aspect_ratio: f64, particles: bool, fluids: bool) -> Scene {
    // Scene 3: All four objects
    let mut objects = HittableList::new();

    // Sphere (front-left)
    let sphere_mat = Material::new(Color::rgb(0.8, 0.2, 0.2))
        .with_specular(0.5, 64.0)
        .with_reflectivity(0.3);
    objects.add(Box::new(Sphere::new(Vec3::new(-1.2, 0.0, -2.0), 0.5, sphere_mat)));

    // Cube (front-right)
    let cube_mat = Material::new(Color::rgb(0.2, 0.4, 0.8))
        .with_specular(0.4, 32.0);
    objects.add(Box::new(Cube::new(Vec3::new(1.2, 0.0, -2.5), 0.8, cube_mat)));

    // Cylinder (back-center)
    let cyl_mat = Material::new(Color::rgb(0.8, 0.7, 0.2))
        .with_specular(0.3, 32.0);
    objects.add(Box::new(Cylinder::new(
        Vec3::new(0.0, -0.5, -3.5),
        Vec3::new(0.0, 1.0, 0.0),
        0.4,
        1.5,
        cyl_mat,
    )));

    // Ground plane
    let plane_mat = Material::new(Color::rgb(0.5, 0.5, 0.5))
        .with_checkerboard(2.0, Color::rgb(0.3, 0.3, 0.3), Color::rgb(0.7, 0.7, 0.7));
    objects.add(Box::new(Plane::new(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        plane_mat,
    )));

    // Bonus: particles
    if particles {
        add_particles(&mut objects);
    }

    // Bonus: fluid layer
    if fluids {
        let water_mat = Material::new(Color::rgb(0.3, 0.5, 0.8))
            .with_ambient(0.05)
            .with_diffuse(0.3)
            .with_specular(0.9, 128.0)
            .with_transparency(0.7, 1.33);
        objects.add(Box::new(FluidSlab::new(
            -0.3, 0.15,
            -3.0, 3.0,
            -5.0, -1.0,
            water_mat,
        )));
    }

    let lights = vec![
        PointLight::new(Vec3::new(3.0, 4.0, 2.0), 0.8, Color::rgb(1.0, 1.0, 1.0)),
        PointLight::new(Vec3::new(-2.0, 3.0, 0.0), 0.4, Color::rgb(0.8, 0.9, 1.0)),
    ];

    let camera = Camera::new(
        Vec3::new(0.0, 1.5, 3.0),
        Vec3::new(0.0, 0.0, -2.0),
        Vec3::new(0.0, 1.0, 0.0),
        55.0,
        aspect_ratio,
    );

    Scene {
        objects,
        lights,
        background: Color::rgb(0.3, 0.5, 0.7),
        ambient_intensity: 0.8,
        camera,
    }
}

pub fn scene4(aspect_ratio: f64, particles: bool, fluids: bool) -> Scene {
    // Scene 4: Same objects as scene 3 but different camera position
    let mut objects = HittableList::new();

    // Same objects as scene 3
    let sphere_mat = Material::new(Color::rgb(0.8, 0.2, 0.2))
        .with_specular(0.5, 64.0)
        .with_reflectivity(0.3);
    objects.add(Box::new(Sphere::new(Vec3::new(-1.2, 0.0, -2.0), 0.5, sphere_mat)));

    let cube_mat = Material::new(Color::rgb(0.2, 0.4, 0.8))
        .with_specular(0.4, 32.0);
    objects.add(Box::new(Cube::new(Vec3::new(1.2, 0.0, -2.5), 0.8, cube_mat)));

    let cyl_mat = Material::new(Color::rgb(0.8, 0.7, 0.2))
        .with_specular(0.3, 32.0);
    objects.add(Box::new(Cylinder::new(
        Vec3::new(0.0, -0.5, -3.5),
        Vec3::new(0.0, 1.0, 0.0),
        0.4,
        1.5,
        cyl_mat,
    )));

    let plane_mat = Material::new(Color::rgb(0.5, 0.5, 0.5))
        .with_checkerboard(2.0, Color::rgb(0.3, 0.3, 0.3), Color::rgb(0.7, 0.7, 0.7));
    objects.add(Box::new(Plane::new(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        plane_mat,
    )));

    // Bonus: particles
    if particles {
        add_particles(&mut objects);
    }

    // Bonus: fluid layer
    if fluids {
        let water_mat = Material::new(Color::rgb(0.3, 0.5, 0.8))
            .with_ambient(0.05)
            .with_diffuse(0.3)
            .with_specular(0.9, 128.0)
            .with_transparency(0.7, 1.33);
        objects.add(Box::new(FluidSlab::new(
            -0.3, 0.15,
            -3.0, 3.0,
            -5.0, -1.0,
            water_mat,
        )));
    }

    let lights = vec![
        PointLight::new(Vec3::new(3.0, 4.0, 2.0), 0.8, Color::rgb(1.0, 1.0, 1.0)),
        PointLight::new(Vec3::new(-2.0, 3.0, 0.0), 0.4, Color::rgb(0.8, 0.9, 1.0)),
    ];

    // Different camera angle - viewing from the right side, higher up
    let camera = Camera::new(
        Vec3::new(3.0, 2.5, 1.0),
        Vec3::new(0.0, 0.0, -2.5),
        Vec3::new(0.0, 1.0, 0.0),
        55.0,
        aspect_ratio,
    );

    Scene {
        objects,
        lights,
        background: Color::rgb(0.3, 0.5, 0.7),
        ambient_intensity: 0.8,
        camera,
    }
}
