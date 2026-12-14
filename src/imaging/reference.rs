use super::*;
use image::{AnimationDecoder, ImageDecoder, ImageReader};
use rayon::prelude::*;
type Color = [u8; 4];
pub fn rgb(s: &str) -> Result<Color> {
    ensure!(
        s.starts_with('#') && s.len() == 7,
        "Expected a #RRGGBB color"
    );
    drawing::color(s)
}
fn size(w: i64, h: i64) -> Result<(u32, u32)> {
    ensure!(
        (1..=16384).contains(&w) && (1..=16384).contains(&h) && w * h <= 16777216,
        "Use positive dimensions up to 16 megapixels and 16384 per side"
    );
    Ok((w as u32, h as u32))
}
fn load(f: &str) -> Result<RgbaImage> {
    let reader = ImageReader::open(f)?.with_guessed_format()?;
    let format = reader.format();
    let mut decoder = reader.into_decoder()?;
    let (w, h) = decoder.dimensions();
    size(w.into(), h.into())?;
    if format == Some(image::ImageFormat::Gif) {
        let mut frames =
            image::codecs::gif::GifDecoder::new(std::io::BufReader::new(fs::File::open(f)?))?
                .into_frames();
        let first = frames.next().context("Empty image")??;
        ensure!(
            frames.next().is_none(),
            "Use a still image or export one frame first"
        );
        return Ok(first.into_buffer());
    }
    let orientation = decoder.orientation()?;
    let mut img = image::DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation);
    Ok(img.into_rgba8())
}
// Median cut on a bounded sample, sorted by population and RGB for reproducibility.
fn palette(im: &RgbaImage, count: i64) -> Result<Vec<Color>> {
    ensure!((1..=256).contains(&count), "colors must be 1-256");
    let step = im.width().max(im.height()).div_ceil(1024) as usize;
    let mut pixels = vec![];
    for y in (0..im.height()).step_by(step) {
        for x in (0..im.width()).step_by(step) {
            let [r, g, b, a] = im.get_pixel(x, y).0;
            if a != 0 {
                pixels.push([r, g, b, 255]);
            }
        }
    }
    ensure!(!pixels.is_empty(), "No visible pixels in reference sample");
    fn channel(px: &[Color]) -> Option<usize> {
        let mut range = [0; 3];
        for i in 0..3 {
            let mut lo = 255;
            let mut hi = 0;
            for c in px {
                lo = lo.min(c[i]);
                hi = hi.max(c[i]);
            }
            range[i] = hi - lo;
        }
        (0..3).filter(|&i| range[i] > 0).max_by_key(|&i| range[i])
    }
    let mut groups = vec![(channel(&pixels), pixels)];
    while groups.len() < count as usize {
        let Some((i, _)) = groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.0.is_some())
            .max_by_key(|(_, g)| g.1.len())
        else {
            break;
        };
        let (ch, mut px) = groups.swap_remove(i);
        let ch = ch.unwrap();
        px.sort_unstable_by_key(|c| c[ch]);
        let mid = px.len() / 2;
        let key = px[mid][ch];
        let mut cut = px.partition_point(|c| c[ch] <= key);
        if cut == px.len() {
            cut = px.partition_point(|c| c[ch] < key);
        }
        let right = px.split_off(cut);
        groups.push((channel(&px), px));
        groups.push((channel(&right), right));
    }
    let mut result = vec![];
    for (_, px) in groups {
        let mut col = [255; 4];
        for i in 0..3 {
            col[i] =
                ((px.iter().map(|p| p[i] as usize).sum::<usize>() + px.len() / 2) / px.len()) as u8;
        }
        result.push((px.len(), col));
    }
    result.sort_unstable();
    Ok(result.into_iter().rev().map(|(_, c)| c).collect())
}
fn remove(im: &mut RgbaImage, c: &str, tolerance: i64, connected: bool) -> Result<()> {
    let target = rgb(c)?;
    let t = u8::try_from(tolerance).context("tolerance must be 0-255")?;
    let (w, h) = im.dimensions();
    let mut mask: Vec<bool> = im
        .pixels()
        .map(|p| (0..3).all(|i| p[i].abs_diff(target[i]) <= t))
        .collect();
    let mut queue = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if connected && x != 0 && y != 0 && x + 1 < w && y + 1 < h {
                continue;
            }
            queue.push((x, y));
            while let Some((x, y)) = queue.pop() {
                if x >= w || y >= h {
                    continue;
                }
                let idx = (y * w + x) as usize;
                if !mask[idx] {
                    continue;
                }
                mask[idx] = false;
                im.put_pixel(x, y, Rgba([0; 4]));
                if connected {
                    queue.extend([
                        (x.wrapping_sub(1), y),
                        (x + 1, y),
                        (x, y.wrapping_sub(1)),
                        (x, y + 1),
                    ]);
                }
            }
        }
    }
    Ok(())
}
fn clean(im: &mut RgbaImage, a: &V) -> Result<()> {
    let threshold = a.i("alpha_threshold");
    ensure!(
        (1..=255).contains(&threshold),
        "alpha_threshold must be 1-255"
    );
    let src = a.b("remove_isolated").then(|| im.clone());
    for (x, y, p) in im.enumerate_pixels_mut() {
        let isolated = src.as_ref().is_some_and(|s| {
            !(y.saturating_sub(1)..=y + 1).any(|yy| {
                (x.saturating_sub(1)..=x + 1).any(|xx| {
                    (xx != x || yy != y)
                        && s.get_pixel_checked(xx, yy)
                            .is_some_and(|px| px[3] as i64 >= threshold)
                })
            })
        });
        if isolated || i64::from(p[3]) < threshold {
            *p = Rgba([0; 4]);
        } else {
            p[3] = 255;
        }
    }
    Ok(())
}
fn map(im: &mut RgbaImage, palette: &[Color]) -> Result<()> {
    ensure!(
        (1..=256).contains(&palette.len()),
        "Palette needs 1-256 colors"
    );
    im.par_chunks_mut(4 * 8192).for_each(|chunk| {
        let mut lookup = HashMap::new();
        for px in chunk.as_chunks_mut::<4>().0 {
            let key = [px[0], px[1], px[2]];
            let c = lookup.entry(key).or_insert_with(|| {
                palette
                    .iter()
                    .min_by_key(|c| {
                        (0..3)
                            .map(|i| (i32::from(c[i]) - i32::from(key[i])).pow(2))
                            .sum::<i32>()
                    })
                    .unwrap()
            });
            px[..3].copy_from_slice(&c[..3]);
        }
    });
    Ok(())
}
pub fn reference(n: &str, a: &V) -> Result<String> {
    let file = a.s("filename");
    let mut im = load(file)?;
    let colors = a.i("colors");
    if n == "extract_reference_palette" {
        return Ok(json!(
            palette(&im, colors)?
                .into_iter()
                .map(drawing::hex)
                .collect::<Vec<_>>()
        )
        .to_string());
    }
    if n == "remove_background" {
        remove(&mut im, a.s("color"), a.i("tolerance"), a.b("connected"))?;
    }
    if n == "pixelate_image" && !a.s("background").is_empty() {
        remove(&mut im, a.s("background"), a.i("tolerance"), true)?;
    }
    if matches!(n, "pixelate_image" | "resize_nearest_neighbor") {
        let (w, h) = size(a.i("width"), a.i("height"))?;
        im = if n == "pixelate_image" {
            imageops::thumbnail(&im, w, h)
        } else {
            imageops::resize(&im, w, h, imageops::FilterType::Nearest)
        };
    }
    if matches!(n, "pixelate_image" | "clean_pixel_art") {
        clean(&mut im, a)?;
    }
    if matches!(n, "pixelate_image" | "match_reference_palette") {
        let reference = a.s("reference");
        if n == "match_reference_palette" {
            ensure!(
                reference.is_empty() != a["palette"].is_null(),
                "Provide exactly one of reference or palette"
            );
        }
        let target = if !reference.is_empty() {
            palette(&load(reference)?, colors)?
        } else if a["palette"].is_null() {
            palette(&im, colors)?
        } else {
            a.list("palette")
                .iter()
                .map(|c| rgb(c.as_str().unwrap_or_default()))
                .collect::<Result<Vec<_>>>()?
        };
        map(&mut im, &target)?;
    }
    let dest = a.s("output_filename");
    ensure!(
        core::key(dest)? != core::key(file)?,
        "Choose a separate output path"
    );
    let stage = Stage::new(dest, a.b("overwrite"))?;
    if core::is_sprite(&stage.dest) {
        let src = stage.tmp.with_file_name("source.png");
        im.save(&src)?;
        core::command(&["--batch", path(&src)?, "--save-as", path(&stage.tmp)?])?;
    } else {
        ensure!(
            dest.to_lowercase().ends_with(".png"),
            "Output must be .png or .aseprite"
        );
        im.save(&stage.tmp)?;
    }
    stage.publish()?;
    Ok(json!({"output":dest,"width":im.width(),"height":im.height()}).to_string())
}
