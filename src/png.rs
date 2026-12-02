use std::io::Cursor;

use crate::error::{Error, Result};
use crate::options::Style;
use crate::qr::{Logo, MAX_LOGO_RATIO, Matrix, RenderOptions};

pub(crate) fn render(matrix: &Matrix, options: &RenderOptions, logo: Option<&Logo>) -> Result<Vec<u8>> {
    let total = u32::try_from(matrix.width())
        .ok()
        .and_then(|width| width.checked_add(options.margin.checked_mul(2)?))
        .ok_or(Error::SizeTooSmall {
            size: options.size,
            minimum: u32::MAX,
        })?;
    let size = options.size;
    let scale = size / total;

    if scale == 0 {
        return Err(Error::SizeTooSmall { size, minimum: total });
    }

    let offset = (size - scale * total) / 2;
    let side = size as usize;
    let background = options.background;
    let mut pixels = [background.r, background.g, background.b, background.a].repeat(side * side);

    let foreground = [
        options.foreground.r,
        options.foreground.g,
        options.foreground.b,
        options.foreground.a,
    ];
    let origin = offset + options.margin * scale;

    for y in 0..matrix.width() {
        for x in 0..matrix.width() {
            if !matrix.is_dark(x, y) {
                continue;
            }

            let left = origin as usize + x * scale as usize;
            let top = origin as usize + y * scale as usize;
            let round = options.style == Style::Dot && !matrix.is_finder(x, y);

            fill_module(&mut pixels, side, (left, top), scale as usize, round, foreground);
        }
    }

    if let Some(logo) = logo {
        merge_logo(&mut pixels, side, scale * matrix.width() as u32, origin, logo)?;
    }

    encode(&pixels, size)
}

fn fill_module(pixels: &mut [u8], side: usize, (left, top): (usize, usize), scale: usize, round: bool, color: [u8; 4]) {
    let radius = scale as f32 / 2.0;

    for dy in 0..scale {
        for dx in 0..scale {
            if round {
                let (cx, cy) = (dx as f32 + 0.5 - radius, dy as f32 + 0.5 - radius);

                if cx * cx + cy * cy > radius * radius {
                    continue;
                }
            }

            let at = ((top + dy) * side + left + dx) * 4;
            pixels[at..at + 4].copy_from_slice(&color);
        }
    }
}

fn merge_logo(pixels: &mut [u8], side: usize, code_width: u32, origin: u32, logo: &Logo) -> Result<()> {
    if !(logo.ratio > 0.0 && logo.ratio <= MAX_LOGO_RATIO) {
        return Err(Error::Logo(format!(
            "the ratio [{}] must be above 0 and at most {MAX_LOGO_RATIO}",
            logo.ratio
        )));
    }

    let decoded = decode_logo(&logo.bytes)?;
    let target = (code_width as f32 * logo.ratio).floor().max(1.0);
    let factor = target / decoded.width.max(decoded.height) as f32;
    let width = ((decoded.width as f32 * factor).round() as usize).max(1);
    let height = ((decoded.height as f32 * factor).round() as usize).max(1);
    let left = origin as usize + (code_width as usize - width) / 2;
    let top = origin as usize + (code_width as usize - height) / 2;

    for y in 0..height {
        for x in 0..width {
            let source = decoded.sample(
                (x as f32 + 0.5) / width as f32 * decoded.width as f32 - 0.5,
                (y as f32 + 0.5) / height as f32 * decoded.height as f32 - 0.5,
            );
            let at = ((top + y) * side + left + x) * 4;

            blend(&mut pixels[at..at + 4], source);
        }
    }

    Ok(())
}

fn blend(destination: &mut [u8], source: [f32; 4]) {
    let source_alpha = source[3] / 255.0;
    let destination_alpha = f32::from(destination[3]) / 255.0;
    let alpha = source_alpha + destination_alpha * (1.0 - source_alpha);

    if alpha <= 0.0 {
        return;
    }

    for channel in 0..3 {
        let value = (source[channel] * source_alpha
            + f32::from(destination[channel]) * destination_alpha * (1.0 - source_alpha))
            / alpha;
        destination[channel] = value.round().clamp(0.0, 255.0) as u8;
    }

    destination[3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
}

struct Logo8 {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Logo8 {
    /// Bilinear sample at a fractional pixel position.
    fn sample(&self, x: f32, y: f32) -> [f32; 4] {
        let x = x.clamp(0.0, (self.width - 1) as f32);
        let y = y.clamp(0.0, (self.height - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize, channel: usize| f32::from(self.rgba[(y * self.width + x) * 4 + channel]);

        std::array::from_fn(|channel| {
            let top = at(x0, y0, channel) * (1.0 - fx) + at(x1, y0, channel) * fx;
            let bottom = at(x0, y1, channel) * (1.0 - fx) + at(x1, y1, channel) * fx;

            top * (1.0 - fy) + bottom * fy
        })
    }
}

fn decode_logo(bytes: &[u8]) -> Result<Logo8> {
    let invalid = |error: png::DecodingError| Error::Logo(error.to_string());
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());

    let mut reader = decoder.read_info().map_err(invalid)?;
    let mut buffer = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or_else(|| Error::Logo("the image is too large".into()))?
    ];
    let frame = reader.next_frame(&mut buffer).map_err(invalid)?;
    let (color, _) = reader.output_color_type();
    let data = &buffer[..frame.buffer_size()];
    let (width, height) = (frame.width as usize, frame.height as usize);

    if width == 0 || height == 0 {
        return Err(Error::Logo("the image is empty".into()));
    }

    let rgba = match color {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|[r, g, b]| [*r, *g, *b, 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => data
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|[g, a]| [*g, *g, *g, *a])
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err(Error::Logo("indexed images were not expanded".into())),
    };

    Ok(Logo8 { width, height, rgba })
}

fn encode(pixels: &[u8], size: u32) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);

    let to_error = |error: png::EncodingError| Error::Png(error.to_string());
    let mut writer = encoder.write_header().map_err(to_error)?;
    writer.write_image_data(pixels).map_err(to_error)?;
    writer.finish().map_err(to_error)?;

    Ok(out)
}
