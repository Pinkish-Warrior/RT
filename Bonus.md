# Add Particles and Fluids Bonus Features

## Context
The AUDITME.md bonus checklist requires particles and fluids. All other criteria pass. These two features need to be added behind CLI flags (`--particles`, `--fluids`) to complete the bonus section.

## Approach

### Particles (`--particles` / `-p`)
Implement particles as a collection of small spheres scattered in the scene, rendered as glowing emissive points. Each particle has a position, color, and radius. When the flag is enabled, particles are added to scenes 3 and 4.

- New file: `src/objects/particles.rs` — `ParticleSystem` struct holding a list of small spheres
- Particles are added as regular `Sphere` objects with emissive material properties
- Scene integration: add a cluster of colored particles (e.g. floating sparks/dust) to scenes 3 & 4

### Fluids (`--fluids` / `-l`)
Implement a fluid-like visual effect using a transparent, refractive volume — a large flattened sphere or plane-bounded region that simulates a water surface. When rays pass through it, they refract, creating a liquid look.

- New file: `src/objects/fluid.rs` — `FluidPlane` struct: a thin slab between two parallel planes with refractive/transparent material
- When a ray enters the slab, it refracts (Snell's law) giving a water-like distortion effect
- Scene integration: add a shallow fluid layer at a low Y position in scenes 3 & 4

### Files to modify
- `src/objects/mod.rs` — add `pub mod particles; pub mod fluid;`
- `src/render.rs` — add `particles` and `fluids` fields to `RenderOptions`
- `src/main.rs` — add `--particles` and `--fluids` CLI flags
- `src/scenes.rs` — conditionally add particles/fluid to scenes 3 & 4
- `src/scene.rs` — add `particles` and `fluid` fields to `Scene`
- `docs/DOCUMENTATION.md` — document new flags

### Simpler alternative
Since particles and fluids don't need to be physics simulations (the audit just asks "is it possible to add particles/fluids?"), we can keep it visual:
- **Particles**: scatter small glowing spheres in the scene
- **Fluids**: add a transparent refractive plane that looks like water

## Verification
1. `cargo build` compiles
2. `cargo run --release -- --scene 3 -W 200 -H 150 --particles > test_particles.ppm`
3. `cargo run --release -- --scene 3 -W 200 -H 150 --fluids > test_fluids.ppm`
4. Convert to PNG and verify particles/fluid are visible
5. Re-render scene 3 and 4 at 800x600 with all bonus flags
