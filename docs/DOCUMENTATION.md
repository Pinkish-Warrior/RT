# RT Ray Tracer Documentation

## How It Works

The ray tracer simulates light by casting rays from a virtual camera through each pixel of the output image. For each ray, it checks for intersections with objects in the scene. When a ray hits an object, the renderer calculates lighting using the Blinn-Phong model, traces shadow rays toward light sources, and optionally computes reflections and refractions recursively.

Output is written as a PPM (Portable PixMap) P3 file to stdout.

## Features

- **4 object types**: sphere, cube, plane, cylinder
- **Blinn-Phong shading**: ambient + diffuse + specular lighting
- **Shadow casting**: accurate shadow rays to each light source
- **Multiple lights**: scenes can have any number of point lights
- **Configurable camera**: position, look-at target, field of view
- **Configurable resolution**: via `--width` and `--height` flags
- **Parallel rendering**: uses Rayon for multi-threaded pixel computation
- **Bonus features** (behind CLI flags):
  - Reflections (`--reflect`)
  - Refractions (`--refract`)
  - Textures (`--textures`) — checkerboard patterns

---

## Creating Objects

Objects are defined in scene files (`src/scenes.rs`). Here's how to create each type:

### Sphere

```rust
use crate::objects::sphere::Sphere;
use crate::vec3::Vec3;
use crate::material::Material;
use crate::color::Color;

// Sphere at position (0, 0, -1) with radius 0.5
let mat = Material::new(Color::rgb(0.8, 0.2, 0.2));
let sphere = Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5, mat);
objects.add(Box::new(sphere));
```

### Cube

```rust
use crate::objects::cube::Cube;

// Cube centered at (1, 0, -2) with side length 1.0
let mat = Material::new(Color::rgb(0.2, 0.4, 0.8));
let cube = Cube::new(Vec3::new(1.0, 0.0, -2.0), 1.0, mat);
objects.add(Box::new(cube));
```

### Plane

```rust
use crate::objects::plane::Plane;

// Horizontal ground plane at y = -0.5, facing upward
let mat = Material::new(Color::rgb(0.5, 0.5, 0.5));
let plane = Plane::new(
    Vec3::new(0.0, -0.5, 0.0),  // point on the plane
    Vec3::new(0.0, 1.0, 0.0),   // surface normal (up)
    mat,
);
objects.add(Box::new(plane));
```

### Cylinder

```rust
use crate::objects::cylinder::Cylinder;

// Cylinder with base at (0, -0.5, -3), pointing up, radius 0.4, height 1.5
let mat = Material::new(Color::rgb(0.8, 0.7, 0.2));
let cyl = Cylinder::new(
    Vec3::new(0.0, -0.5, -3.0),  // base center
    Vec3::new(0.0, 1.0, 0.0),    // axis direction (up)
    0.4,                           // radius
    1.5,                           // height
    mat,
);
objects.add(Box::new(cyl));
```

---

## Changing Brightness

Brightness is controlled by two factors: **light intensity** and **ambient intensity**.

### Light Intensity

Each point light has an intensity value (0.0 to 1.0+):

```rust
use crate::light::PointLight;

// Bright light (intensity 1.0)
let bright = PointLight::new(Vec3::new(2.0, 3.0, 1.0), 1.0, Color::rgb(1.0, 1.0, 1.0));

// Dim light (intensity 0.3)
let dim = PointLight::new(Vec3::new(2.0, 3.0, 1.0), 0.3, Color::rgb(1.0, 1.0, 1.0));
```

### Ambient Intensity

The scene's `ambient_intensity` controls minimum brightness for unlit areas:

```rust
Scene {
    // ...
    ambient_intensity: 1.0,  // bright ambient (scene 1)
    // vs
    ambient_intensity: 0.6,  // darker ambient (scene 2)
}
```

### Material Properties

Each material has `ambient`, `diffuse`, and `specular` coefficients:

```rust
let mat = Material::new(Color::rgb(0.8, 0.2, 0.2))
    .with_diffuse(0.7)           // how much diffuse light is reflected
    .with_specular(0.5, 64.0);   // specular strength and shininess
```

---

## Changing Camera Position and Angle

The camera is defined by its position, where it looks, and its field of view:

```rust
use crate::camera::Camera;

let camera = Camera::new(
    Vec3::new(0.0, 1.5, 3.0),   // look_from: camera position
    Vec3::new(0.0, 0.0, -2.0),  // look_at: point the camera aims at
    Vec3::new(0.0, 1.0, 0.0),   // vup: which direction is "up"
    55.0,                         // vfov: vertical field of view in degrees
    aspect_ratio,                 // width / height
);
```

To view the same scene from a different angle, change `look_from`:

```rust
// Original view (front)
let cam1 = Camera::new(Vec3::new(0.0, 1.5, 3.0), ...);

// Side view (from the right)
let cam2 = Camera::new(Vec3::new(3.0, 2.5, 1.0), ...);
```

---

## Resolution

Resolution is set via command-line arguments:

```bash
# Full resolution (default)
cargo run --release -- --scene 1 -W 800 -H 600 > output.ppm

# Low resolution for testing
cargo run --release -- --scene 1 -W 200 -H 150 > test.ppm

# Custom resolution
cargo run --release -- --scene 1 -W 1200 -H 900 > hires.ppm
```

---

## Bonus Features

### Reflections (`-r` / `--reflect`)

Makes objects with `reflectivity > 0` reflect their surroundings:

```rust
let mat = Material::new(Color::rgb(0.8, 0.8, 0.8))
    .with_reflectivity(0.5);  // 50% reflective
```

### Refractions (`-f` / `--refract`)

Makes objects with `transparency > 0` transmit light through them:

```rust
let mat = Material::new(Color::rgb(1.0, 1.0, 1.0))
    .with_transparency(0.8, 1.5);  // 80% transparent, glass-like IOR
```

### Textures (`-t` / `--textures`)

Applies patterns to object surfaces:

```rust
let mat = Material::new(Color::rgb(0.5, 0.5, 0.5))
    .with_checkerboard(2.0, Color::rgb(0.3, 0.3, 0.3), Color::rgb(0.7, 0.7, 0.7));
```

### Particles (`-p` / `--particles`)

Adds small glowing particle spheres to scenes 3 and 4. Particles are scattered around the scene as colorful emissive points — warm sparks, cool dots, and white sparkles:

```bash
cargo run --release -- --scene 3 --particles > scene3_particles.ppm
```

### Fluids (`-l` / `--fluids`)

Adds a transparent refractive fluid layer (water surface) to scenes 3 and 4. The fluid is a horizontal slab with an index of refraction of 1.33 (water) that distorts objects seen through it:

```bash
cargo run --release -- --scene 3 --fluids --refract > scene3_fluids.ppm
```

Note: Use `--refract` alongside `--fluids` so rays passing through the fluid slab are refracted.

---

## Project Structure

```
src/
├── main.rs          # CLI entry point
├── vec3.rs          # 3D vector math
├── ray.rs           # Ray definition
├── camera.rs        # Camera and ray generation
├── color.rs         # RGB color type
├── material.rs      # Material properties
├── hit.rs           # Hit detection trait and records
├── light.rs         # Point light sources
├── scene.rs         # Scene container
├── render.rs        # Core rendering engine
├── ppm.rs           # PPM file output
├── scenes.rs        # 4 predefined demo scenes
└── objects/
    ├── sphere.rs    # Sphere intersection
    ├── plane.rs     # Plane intersection
    ├── cube.rs      # Cube (AABB) intersection
    ├── cylinder.rs  # Cylinder intersection
    ├── particles.rs # Particle system (small emissive spheres)
    └── fluid.rs     # Fluid slab (refractive water volume)
```
