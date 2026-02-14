use crate::color::Color;
use std::io::{self, Write};

pub fn write_ppm<W: Write>(writer: &mut W, width: usize, height: usize, pixels: &[Color]) -> io::Result<()> {
    // PPM Header
    writeln!(writer, "P3")?;
    writeln!(writer, "# RT Ray Tracer output")?;
    writeln!(writer, "# Resolution: {}x{}", width, height)?;
    writeln!(writer, "# Max color value (255): each R, G, B channel ranges from 0 to 255")?;
    writeln!(writer, "# Pixel data: R G B per pixel, left-to-right, top-to-bottom")?;
    writeln!(writer, "{} {}", width, height)?;
    writeln!(writer, "255")?;
    for pixel in pixels {
        let (r, g, b) = pixel.to_ppm();
        writeln!(writer, "{} {} {}", r, g, b)?;
    }
    Ok(())
}
