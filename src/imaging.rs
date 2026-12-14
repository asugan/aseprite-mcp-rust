use super::*;
use crate::core::{Stage, path};
use font8x8::UnicodeFonts;
use image::{Pixel, Rgba, RgbaImage, imageops};
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    io::Cursor,
};
mod reference;
pub use reference::reference;
pub type Frame = (Arc<RgbaImage>, i64);
type Frames = BTreeMap<i64, Frame>;
#[derive(PartialEq)]
struct CacheKey {
    path: PathBuf,
    revision: core::Revision,
    layer: String,
    first: i64,
    last: i64,
}
// Invalidate on replacement as well as modification. Bound decoded frames to 32 MiB.
static CACHE: Mutex<VecDeque<(CacheKey, Frames)>> = Mutex::new(VecDeque::new());
fn span(f: &str, layer: &str, first: i64, last: i64) -> Result<Frames> {
    let input = core::key(f)?;
    let key = CacheKey {
        revision: core::revision(&input)?.context("File not found")?,
        path: input.clone(),
        layer: layer.into(),
        first,
        last,
    };
    if let Some((_, frames)) = CACHE.lock().unwrap().iter().find(|(k, _)| *k == key) {
        return Ok(frames.clone());
    }
    let tmp = tempfile::tempdir()?;
    let png = tmp.path().join("sheet.png");
    let data = tmp.path().join("data.json");
    let range = format!("{},{}", first - 1, last - 1);
    let mut args = vec!["--batch"];
    if !layer.is_empty() {
        args.extend(["--layer", layer]);
    }
    if last > 0 {
        args.extend(["--frame-range", &range]);
    }
    args.extend([
        path(&input)?,
        "--sheet",
        path(&png)?,
        "--sheet-type",
        "horizontal",
        "--data",
        path(&data)?,
        "--format",
        "json-array",
        "--list-layers",
    ]);
    core::command(&args)?;
    let meta: V = serde_json::from_slice(
        &fs::read(data).context("Failed to render sprite; layer not found or unsupported image")?,
    )?;
    ensure!(
        layer.is_empty() || !meta["meta"].list("layers").is_empty(),
        "Layer '{layer}' not found"
    );
    let sheet = image::open(png)?.into_rgba8();
    let mut frames = Frames::new();
    for (i, e) in meta.list("frames").iter().enumerate() {
        let r = &e["frame"];
        let [x, y, w, h] = ["x", "y", "w", "h"].map(|k| r.i(k) as u32);
        ensure!(
            w > 0
                && h > 0
                && x.saturating_add(w) <= sheet.width()
                && y.saturating_add(h) <= sheet.height(),
            "Invalid sheet dimensions"
        );
        frames.insert(
            first + i as i64,
            (
                Arc::new(imageops::crop_imm(&sheet, x, y, w, h).to_image()),
                e.i("duration"),
            ),
        );
    }
    ensure!(
        !frames.is_empty() && (last == 0 || frames.len() as i64 == last - first + 1),
        "Incomplete frame render"
    );
    if Some(&key.revision) == core::revision(&input)?.as_ref() {
        let mut cache = CACHE.lock().unwrap();
        cache.push_front((key, frames.clone()));
        let mut bytes = 0;
        cache.retain(|(_, f)| {
            bytes += f.values().map(|(im, _)| im.len()).sum::<usize>();
            bytes <= 32 * 1024 * 1024
        });
    }
    Ok(frames)
}
pub fn render(f: &str, layer: &str, first: i64, last: i64) -> Result<Frames> {
    let [w, h, total] = core::header(Path::new(f))?;
    ensure!(
        first >= 1 && last >= first && last <= total,
        "Frame out of range"
    );
    let count = last - first + 1;
    ensure!(
        count <= 512 && w * h * count <= 16777216,
        "Select a shorter clip (512 frames, 16 megapixels total)"
    );
    let chunk = (16384 / w).max(1);
    let mut frames = Frames::new();
    for i in (first..=last).step_by(chunk as usize) {
        frames.extend(span(f, layer, i, last.min(i + chunk - 1))?);
    }
    Ok(frames)
}
pub fn clip(a: &V) -> Result<(i64, i64, String)> {
    let tag = a.s("tag");
    if tag.is_empty() {
        return Ok((
            1,
            core::header(Path::new(a.s("filename")))?[2],
            "forward".into(),
        ));
    }
    let info: V = serde_json::from_str(&lua::simple("get_sprite_info", a)?)?;
    let entry = info
        .list("tags")
        .iter()
        .find(|e| e.s("name") == tag)
        .context("Tag not found")?;
    Ok((entry.i("from"), entry.i("to"), entry.s("direction").into()))
}
fn label(im: &mut RgbaImage, x: i64, y: i64, text: &str) {
    for (i, c) in text.chars().enumerate() {
        if let Some(rows) = font8x8::BASIC_FONTS.get(c) {
            for (j, row) in rows.iter().enumerate() {
                for col in 0..8 {
                    if row & (1 << col) != 0
                        && let Some(p) = im.get_pixel_mut_checked(
                            (x + i as i64 * 8 + col) as u32,
                            (y + j as i64) as u32,
                        )
                    {
                        *p = Rgba([32, 32, 32, 255]);
                    }
                }
            }
        }
    }
}
fn layout(
    count: i64,
    w: i64,
    h: i64,
    scale: i64,
    left: i64,
    top: i64,
) -> Result<(i64, i64, i64, i64)> {
    let size = |cols: i64, s: i64| {
        let rows = (count + cols - 1) / cols;
        (
            cols * (left + w * s + 16) + 16,
            rows * (top + h * s + 16) + 16,
        )
    };
    let long = w.max(h);
    let mut best = None;
    for cols in 1..=count.min(4) {
        let rows = (count + cols - 1) / cols;
        let mut s = scale;
        if s == 0 {
            s = (384 / long).max(6.min(768 / long)).max(1);
            while s > 1 {
                let (x, y) = size(cols, s);
                if x.max(y) <= 1568 {
                    break;
                }
                s -= 1;
            }
        }
        let (x, y) = size(cols, s);
        best = best.max(Some((x.max(y) <= 1568, s, -cols * rows, cols, x, y)));
    }
    let (_, s, _, cols, x, y) = best.context("No frames")?;
    ensure!(x.max(y) <= 8192, "Image would be larger than 8192 px");
    Ok((s, cols, x, y))
}
pub fn view(a: &V, contact: bool) -> Result<(String, Vec<u8>)> {
    let f = a.s("filename");
    let layer = a.s("layer_name");
    let scale = a.i("scale");
    ensure!((0..=64).contains(&scale), "Invalid scale");
    let mut frames = Frames::new();
    let region = analysis::region(a.s("region"))?;
    let total = if core::is_sprite(Path::new(f)) {
        core::header(Path::new(f))?[2]
    } else {
        frames = span(f, layer, 1, 0)?;
        frames.len() as i64
    };
    let picked = if contact {
        let samples = a.i("samples");
        ensure!((2..=16).contains(&samples), "samples must be 2-16");
        let (first, last, d) = clip(a)?;
        let count = samples.min(last - first + 1);
        let mut ids: Vec<_> = (0..count)
            .map(|i| {
                first
                    + ((i * (last - first)) as f64 / (count - 1).max(1) as f64).round_ties_even()
                        as i64
            })
            .collect();
        if d.contains("reverse") {
            ids.reverse()
        }
        ids
    } else {
        analysis::frames(a.s("frames"), Some(total), 16)?
    };
    if frames.is_empty() {
        let mut ids = picked.clone();
        ids.sort();
        let mut rest = ids.as_slice();
        while let Some(&first) = rest.first() {
            let len = rest
                .iter()
                .enumerate()
                .take_while(|(i, id)| **id == first + *i as i64)
                .count();
            frames.extend(render(f, layer, first, first + len as i64 - 1)?);
            rest = &rest[len..];
        }
    }
    let (sw, sh) = frames[&picked[0]].0.dimensions();
    let [x, y, rw, rh] = region;
    let (ox, oy) = (x.max(0), y.max(0));
    let (w, h) = if rw == 0 {
        (sw as i64, sh as i64)
    } else {
        ((x + rw).min(sw as i64) - ox, (y + rh).min(sh as i64) - oy)
    };
    ensure!(w > 0 && h > 0, "Region is outside the sprite");
    let rulers = a.b("rulers");
    let grid = a.b("grid");
    let (left, top) = if rulers { (30, 36) } else { (0, 18) };
    let (s, cols, ow, oh) = layout(picked.len() as i64, w, h, scale, left, top)?;
    let mut out = RgbaImage::from_pixel(ow as u32, oh as u32, Rgba([255; 4]));
    for (i, id) in picked.iter().enumerate() {
        let (im, ms) = &frames[id];
        let px = 16 + i as i64 % cols * (left + w * s + 16) + left;
        let py = 16 + i as i64 / cols * (top + h * s + 16) + top;
        let title = format!("frame {id} - {ms}ms");
        label(
            &mut out,
            px,
            py - top + 3,
            &title[..title.len().min((w * s / 8) as usize)],
        );
        if rulers {
            let step = [1, 2, 4, 8, 16, 32, 64]
                .into_iter()
                .find(|i| s * i >= 22)
                .unwrap_or(128);
            for x in 0..w {
                if (x + ox) % step == 0 {
                    label(
                        &mut out,
                        px + x * s + s / 2 - 4,
                        py - 12,
                        &(x + ox).to_string(),
                    );
                }
            }
            for y in 0..h {
                if (y + oy) % step == 0 {
                    label(
                        &mut out,
                        px - 28,
                        py + y * s + s / 2 - 4,
                        &(y + oy).to_string(),
                    );
                }
            }
        }
        for yy in 0..h {
            for xx in 0..w {
                let (x, y) = (xx + ox, yy + oy);
                let c = if (x + y) % 2 == 0 { 236 } else { 250 };
                let mut bg = Rgba([c, c, c, 255]);
                bg.blend(im.get_pixel(x as u32, y as u32));
                for dy in 0..s {
                    for dx in 0..s {
                        let mut p = bg;
                        if grid && s >= 4 && ((dx == 0 && xx > 0) || (dy == 0 && yy > 0)) {
                            let major = if dy == 0 && yy > 0 {
                                y % 8 == 0
                            } else {
                                x % 8 == 0
                            };
                            p.blend(&Rgba([0, 0, 0, if major { 90 } else { 38 }]));
                        }
                        out.put_pixel((px + xx * s + dx) as u32, (py + yy * s + dy) as u32, p);
                    }
                }
            }
        }
    }
    let mut buf = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(out)
        .into_rgb8()
        .write_to(&mut buf, image::ImageFormat::Png)?;
    let bytes = buf.into_inner();
    let shown = picked
        .iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let mut msg = format!("{f}: {sw}x{sh}, {total} frame(s); showing frame(s) {shown}");
    if !layer.is_empty() {
        msg.push_str(&format!(" of layer {layer}"));
    }
    if rw > 0 {
        msg.push_str(&format!(", region {ox},{oy} {w}x{h}"));
    }
    msg.push_str(&format!(" at {s}x."));
    if rulers {
        msg.push_str(" Rulers give sprite coordinates (x across the top, y down the left).");
    }
    if ow.max(oh) > 1568 {
        msg.push_str(&format!(" The image is {ow}x{oh} and may be downscaled; request fewer frames to see every pixel."));
    }
    let dest = a.s("output_filename");
    if !dest.is_empty() {
        ensure!(
            !contact || dest.to_lowercase().ends_with(".png"),
            "Output must be .png"
        );
        let dest = export::suffix(dest, "png");
        ensure!(
            core::key(&dest)? != core::key(f)?,
            "Choose a separate output path"
        );
        let st = Stage::new(&dest, !contact || a.b("overwrite"))?;
        fs::write(&st.tmp, &bytes)?;
        st.publish()?;
        msg.push_str(&format!(" Saved to {dest}."));
    }
    Ok((msg, bytes))
}
