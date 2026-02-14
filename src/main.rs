mod vec3;
mod color;
mod ray;
mod camera;
mod material;
mod hit;
mod light;
mod objects;
mod scene;
mod render;
mod ppm;
mod scenes;

use clap::Parser;
use std::io::{self, BufWriter};

#[derive(Parser)]
#[command(name = "rt", about = "A ray tracer in Rust")]
struct Args {
    /// Scene number to render (1-4)
    #[arg(short, long, default_value_t = 1)]
    scene: u32,

    /// Image width in pixels
    #[arg(short = 'W', long, default_value_t = 800)]
    width: usize,

    /// Image height in pixels
    #[arg(short = 'H', long, default_value_t = 600)]
    height: usize,

    /// Enable reflections
    #[arg(short = 'r', long)]
    reflect: bool,

    /// Enable refractions
    #[arg(short = 'f', long)]
    refract: bool,

    /// Enable textures
    #[arg(short = 't', long)]
    textures: bool,

    /// Enable particles (scenes 3 & 4)
    #[arg(short = 'p', long)]
    particles: bool,

    /// Enable fluids (scenes 3 & 4)
    #[arg(short = 'l', long)]
    fluids: bool,
}

fn main() {
    let args = Args::parse();
    let aspect_ratio = args.width as f64 / args.height as f64;

    eprintln!(
        "Rendering scene {} at {}x{} (reflect={}, refract={}, textures={}, particles={}, fluids={})",
        args.scene, args.width, args.height, args.reflect, args.refract, args.textures,
        args.particles, args.fluids
    );

    let scene = match args.scene {
        1 => scenes::scene1(aspect_ratio),
        2 => scenes::scene2(aspect_ratio),
        3 => scenes::scene3(aspect_ratio, args.particles, args.fluids),
        4 => scenes::scene4(aspect_ratio, args.particles, args.fluids),
        _ => {
            eprintln!("Invalid scene number: {}. Use 1-4.", args.scene);
            std::process::exit(1);
        }
    };

    let opts = render::RenderOptions {
        reflections: args.reflect,
        refractions: args.refract,
        textures: args.textures,
        particles: args.particles,
        fluids: args.fluids,
    };

    let pixels = render::render(&scene, args.width, args.height, &opts);

    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    ppm::write_ppm(&mut writer, args.width, args.height, &pixels)
        .expect("Failed to write PPM output");
}
