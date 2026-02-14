# RT Ray Tracer

A ray tracing renderer written in Rust that generates photorealistic 3D images in PPM format. Supports spheres, cubes, cylinders, and planes with Blinn-Phong lighting, shadows, and optional reflection/refraction effects.

## Building

```bash
cargo build --release
```

## Usage

Render a scene to PPM format (output goes to stdout):

```bash
cargo run --release -- --scene <1-4> [OPTIONS] > output.ppm
```

### Options

| Flag | Description | Default |
|------|-------------|---------|
| `-s, --scene <N>` | Scene number (1-4) | 1 |
| `-W, --width <N>` | Image width in pixels | 800 |
| `-H, --height <N>` | Image height in pixels | 600 |
| `-r, --reflect` | Enable reflections | off |
| `-f, --refract` | Enable refractions | off |
| `-t, --textures` | Enable textures | off |

### Demo Scenes

```bash
# Scene 1: Single sphere with bright lighting
cargo run --release -- --scene 1 > output/scene1.ppm

# Scene 2: Plane and cube with lower brightness
cargo run --release -- --scene 2 > output/scene2.ppm

# Scene 3: All four objects (sphere, cube, cylinder, plane)
cargo run --release -- --scene 3 > output/scene3.ppm

# Scene 4: Same as scene 3 from a different camera angle
cargo run --release -- --scene 4 > output/scene4.ppm

# With bonus features enabled
cargo run --release -- --scene 3 -r -t > output/scene3_bonus.ppm
```

### Quick Testing

Use lower resolutions during development for faster iteration:

```bash
cargo run --release -- --scene 1 -W 200 -H 150 > test.ppm
```

## Documentation

- [Full Documentation](./docs/DOCUMENTATION.md) — how to create objects, change brightness, move the camera
- [Project Summary](./docs/SUMMARY.md)
- [Project Plan](./docs/PROJECT_PLAN.md)
- [Project Workflow](./docs/WORKFLOW.md)
