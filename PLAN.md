# RT Ray Tracer - Implementation Plan

## Context
Build a complete ray tracer in Rust from scratch, following the 8-phase workflow in PROJECTFLOW.md. The project must render 4 mandatory PPM images (800x600) demonstrating spheres, cubes, cylinders, planes with lighting/shadows, and camera repositioning. Bonus features (reflection, refraction, textures) are optional behind CLI flags. No Rust code exists yet.

## Project Structure
```
rt/
├── Cargo.toml
├── src/
│   ├── main.rs          # CLI parsing, scene selection, render entry point
│   ├── vec3.rs           # Vec3 type (points + vectors), math ops
│   ├── ray.rs            # Ray struct (origin + direction)
│   ├── camera.rs         # Camera (position, look-at, FOV, ray generation)
│   ├── color.rs          # Color type (RGB f64), clamping, PPM conversion
│   ├── hit.rs            # HitRecord trait + struct
│   ├── objects/
│   │   ├── mod.rs
│   │   ├── sphere.rs
│   │   ├── plane.rs
│   │   ├── cube.rs
│   │   └── cylinder.rs
│   ├── light.rs          # PointLight, ambient light
│   ├── material.rs       # Material (color, diffuse, reflectivity, etc.)
│   ├── scene.rs          # Scene container (objects, lights, background)
│   ├── render.rs         # Core render loop, ray_color(), shadow rays
│   ├── ppm.rs            # PPM file writer (P3 format)
│   └── scenes.rs         # 4 predefined demo scenes
├── output/               # Generated .ppm images
```

## Implementation Phases

### Phase 1: Foundation & Infrastructure
- `Cargo.toml` with `clap` for CLI args
- `vec3.rs`: Vec3 with Add/Sub/Mul/Div/Neg ops, dot, cross, normalize, length
- `color.rs`: Color(r,g,b) as f64, clamp to [0,255]
- `ray.rs`: Ray { origin, direction }, `at(t)` method
- `camera.rs`: Camera with position, look-at, up, vfov, aspect ratio; `get_ray(u, v)` method
- `ppm.rs`: Write P3 header + pixel rows to stdout
- `main.rs`: Parse `--width`, `--height`, `--scene` args; basic render loop

### Phase 2: Ray-Object Intersection
- `hit.rs`: `Hittable` trait with `hit(ray, t_min, t_max) -> Option<HitRecord>`; HitRecord { t, point, normal, material }
- `sphere.rs`: Quadratic formula intersection, outward normal
- `plane.rs`: Ray-plane intersection with arbitrary normal
- `cube.rs`: AABB slab method, face normals
- `cylinder.rs`: Quadratic for body, disk intersection for caps
- `objects/mod.rs`: `HittableList` to hold all objects

### Phase 3: Lighting & Shading
- `light.rs`: PointLight { position, intensity, color }
- `material.rs`: Material { color, ambient, diffuse, specular, shininess }
- `render.rs`: `ray_color()` — find closest hit, compute Lambertian diffuse + Blinn-Phong specular, shadow ray to each light, ambient term
- Multiple lights support

### Phase 4: Scene Management & Camera
- `scene.rs`: Scene { objects, lights, background, ambient }
- `scenes.rs`: 4 hardcoded scenes matching AUDITME requirements
  - Scene 1: single sphere, bright light
  - Scene 2: plane + cube, lower brightness
  - Scene 3: all 4 objects, proper arrangement
  - Scene 4: same as scene 3, different camera position
- CLI: `--scene 1|2|3|4` selector
- Camera: configurable via scene definitions

### Phase 5: Optimization
- Use `rayon` for parallel pixel rendering (split rows across threads)
- Progress bar via simple stderr output
- Configurable resolution via `--width` / `--height`

### Phase 6: Bonus Features
- Reflection: recursive ray tracing for reflective materials, `--reflect` flag
- Refraction: Snell's law, transparency, `--refract` flag
- Textures: checkerboard pattern on planes, `--textures` flag
- Max recursion depth to prevent infinite bouncing

### Phase 7: Generate Demo Images
- Render all 4 scenes at 800x600 to `output/` directory
- Verify each meets AUDITME criteria

### Phase 8: Documentation
- Update `docs/DOCUMENTATION.md` with usage examples, code snippets for creating objects, changing brightness, moving camera
- Update `README.md` with build/run instructions

## Dependencies
- `clap` — CLI argument parsing
- `rayon` — parallel iteration for rendering

## CLI Interface
```
cargo run -- --scene 1 --width 800 --height 600 > output/scene1.ppm
cargo run -- --scene 2 --width 800 --height 600 > output/scene2.ppm
cargo run -- --scene 3 --width 800 --height 600 > output/scene3.ppm
cargo run -- --scene 4 --width 800 --height 600 > output/scene4.ppm
cargo run -- --scene 3 --width 800 --height 600 --reflect > output/scene3_reflect.ppm
```

## Verification
1. `cargo build` — compiles without errors
2. `cargo run -- --scene 1 --width 100 --height 75 > test.ppm` — quick test render
3. Open .ppm files in an image viewer to verify visual correctness
4. Generate all 4 required 800x600 images
5. Verify shadows visible, brightness differences between scenes, camera angle change between scene 3 and 4
