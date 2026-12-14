use super::*;
use crate::core::{Stage, path};
use fontdue::{Font, FontSettings};
use image::{Rgba, RgbaImage};
use std::{collections::BTreeMap, fs};
type Ink = HashMap<(i64, i64), u8>;
fn fonts() -> BTreeMap<String, PathBuf> {
    fn scan(dir: &Path, found: &mut BTreeMap<String, PathBuf>, depth: usize) {
        if depth == 0 {
            return;
        }
        let Ok(items) = fs::read_dir(dir) else { return };
        for e in items.flatten() {
            let p = e.path();
            if p.is_symlink() {
                continue;
            }
            let bitmap = p.join("font.json").is_file();
            if p.is_dir() && !bitmap {
                scan(&p, found, depth - 1);
            } else if bitmap
                || p.extension().is_some_and(|e| {
                    matches!(
                        e.to_string_lossy().to_lowercase().as_str(),
                        "otf" | "ttf" | "ttc"
                    )
                })
            {
                let Some(name) = p.file_stem() else { continue };
                found
                    .entry(name.to_string_lossy().into_owned())
                    .or_insert(p);
            }
        }
    }
    let mut found = BTreeMap::new();
    if let Some(home) = std::env::home_dir() {
        for key in [
            ".aseprite-mcp/fonts",
            ".fonts",
            ".local/share/fonts",
            "Library/Fonts",
        ] {
            scan(&home.join(key), &mut found, 8);
        }
    }
    for dir in [
        "/usr/share/fonts",
        "/usr/local/share/fonts",
        "/System/Library/Fonts",
        "/Library/Fonts",
        "C:/Windows/Fonts",
    ] {
        scan(Path::new(dir), &mut found, 8);
    }
    found
}
fn bitmap(dir: &Path, a: &V) -> Result<(Ink, i64)> {
    let spec: V = serde_json::from_slice(&fs::read(dir.join("font.json"))?)?;
    let gap = spec["letter_gap"].as_i64().unwrap_or(1);
    let space = spec["space_width"].as_i64().unwrap_or(3);
    let scale = a.i("size");
    ensure!(
        (1..=128).contains(&scale),
        "size is an integer scale factor, use 1-128"
    );
    let mut glyphs = HashMap::new();
    for sheet in spec.list("sheets") {
        let file = sheet.s("file");
        core::check_path(file)?;
        let img = image::open(dir.join(file))?.into_rgba8();
        let (w, h) = (sheet.i("cell_w"), sheet.i("cell_h"));
        ensure!(
            (1..=4096).contains(&w) && (1..=4096).contains(&h),
            "Invalid cell size"
        );
        let dark = sheet.s("ink_rule") == "dark";
        for (row, line) in sheet.list("chars").iter().enumerate() {
            for (col, ch) in line.as_str().unwrap_or_default().chars().enumerate() {
                if glyphs.contains_key(&ch) || !a.s("text").contains(ch) {
                    continue;
                }
                let ox = sheet["origin"][0].as_i64().unwrap_or(0) + col as i64 * w;
                let oy = sheet["origin"][1].as_i64().unwrap_or(0) + row as i64 * h;
                let pixel = |x, y| {
                    img.get_pixel_checked((ox + x) as u32, (oy + y) as u32)
                        .map(|p| p.0)
                        .unwrap_or([255; 4])
                };
                let mut points = vec![];
                let mut advance = 0;
                let bw = if dark {
                    (0..w).take_while(|&x| pixel(x, 0) != [255; 4]).count() as i64
                } else {
                    w
                };
                for y in 0..h {
                    if dark && pixel(0, y) == [255; 4] {
                        break;
                    }
                    for x in 0..bw {
                        let [r, g, b, alpha] = pixel(x, y);
                        if alpha > 0 && (!dark || r.max(g).max(b) < 128) {
                            points.push((x, y - sheet.i("ascent")));
                            advance = advance.max(x + 1);
                        }
                    }
                }
                if advance == 0 {
                    advance = space;
                }
                advance = if sheet.s("advance") == "box" {
                    bw
                } else {
                    advance + gap
                };
                glyphs.insert(ch, (points, advance));
            }
        }
    }
    if let Some(overrides) = spec["overrides"].as_object() {
        for (k, g) in overrides {
            let ch = char::from_u32(k.parse()?).context("Invalid code point")?;
            let mut points = vec![];
            let mut width = 0;
            let ascent = g["ascent"].as_i64().unwrap_or(g.list("rows").len() as i64);
            for (y, row) in g.list("rows").iter().enumerate() {
                for (x, c) in row.as_str().unwrap_or_default().chars().enumerate() {
                    if c != '.' && c != ' ' {
                        points.push((x as i64, y as i64 - ascent));
                        width = width.max(x as i64 + 1);
                    }
                }
            }
            glyphs.insert(ch, (points, width + gap));
        }
    }
    let mut ink = Ink::new();
    let mut pen = 0;
    let spacing = a.i("letter_spacing");
    for c in a.s("text").chars() {
        if let Some((points, advance)) = glyphs.get(&c) {
            ensure!(
                ink.len() as i64 + points.len() as i64 * scale * scale <= 1_000_000,
                "Text too large"
            );
            for (x, y) in points {
                for dy in 0..scale {
                    for dx in 0..scale {
                        ink.insert((pen + x * scale + dx, y * scale + dy), 255);
                    }
                }
            }
            pen += advance * scale + spacing;
        }
    }
    Ok((ink, (pen - spacing).max(0)))
}
fn shape(a: &V) -> Result<(Ink, i64)> {
    let spec = a.s("font");
    let direct = Path::new(spec);
    let file = if direct.exists() {
        direct.to_owned()
    } else {
        fonts()
            .into_iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(spec))
            .with_context(|| format!("Font '{spec}' not found"))?
            .1
    };
    ensure!(
        a.s("text").chars().count() <= 4096 && (0..=16).contains(&a.i("bold")),
        "Invalid text length or bold"
    );
    if file.is_dir() {
        return bitmap(&file, a);
    }
    let size = a.i("size");
    ensure!((1..=1024).contains(&size), "Invalid font size");
    let font =
        Font::from_bytes(fs::read(file)?, FontSettings::default()).map_err(anyhow::Error::msg)?;
    let mut ink = Ink::new();
    let mut pen = 0;
    let spacing = a.i("letter_spacing");
    for c in a.s("text").chars() {
        let (m, mask) = font.rasterize(c, size as f32);
        ensure!(ink.len() + mask.len() <= 1_000_000, "Text too large");
        for (i, v) in mask.into_iter().enumerate() {
            let coverage = if a.b("antialias") {
                v
            } else if v >= 128 {
                255
            } else {
                0
            };
            if coverage > 0 {
                ink.insert(
                    (
                        pen + i64::from(m.xmin) + (i % m.width) as i64,
                        (i / m.width) as i64 - m.height as i64 - i64::from(m.ymin),
                    ),
                    coverage,
                );
            }
        }
        pen += m.advance_width.round() as i64 + spacing;
    }
    Ok((ink, (pen - spacing).max(0)))
}
fn bounds(ink: &Ink) -> [i64; 4] {
    if ink.is_empty() {
        return [0, 0, 0, 0];
    }
    let mut l = i64::MAX;
    let mut t = l;
    let mut r = i64::MIN;
    let mut b = r;
    for &(x, y) in ink.keys() {
        l = l.min(x);
        r = r.max(x);
        t = t.min(y);
        b = b.max(y);
    }
    [l, t, r - l + 1, b - t + 1]
}
pub fn run(n: &str, a: &V) -> Result<String> {
    if n == "list_text_fonts" {
        return Ok(fonts()
            .into_iter()
            .map(|(name, p)| {
                format!(
                    "{name} [{}]",
                    if p.is_dir() { "bitmap" } else { "truetype" }
                )
            })
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let (mut ink, advance) = shape(a).context("ERROR")?;
    let bold = a.i("bold");
    for _ in 0..bold {
        let prev = ink.clone();
        for ((x, y), alpha) in prev {
            ink.entry((x + 1, y)).or_insert(alpha);
            ink.entry((x, y + 1)).or_insert(alpha);
        }
        ensure!(ink.len() <= 1_000_000, "Text too large");
    }
    let [l, t, w, h] = bounds(&ink);
    if n == "measure_text" {
        return Ok(format!(
            "width={w} height={h} advance_width={} above_baseline={} below_baseline={} left_bearing={l}",
            advance + bold,
            -t,
            t + h
        ));
    }
    let anchor = a.s("anchor");
    ensure!(
        matches!(
            anchor,
            "topleft"
                | "top"
                | "topright"
                | "left"
                | "center"
                | "right"
                | "bottomleft"
                | "bottom"
                | "bottomright"
                | "baselineleft"
                | "baseline"
                | "baselineright"
        ),
        "Invalid anchor"
    );
    if ink.is_empty() {
        return Ok("OK: nothing to draw".into());
    }
    let mut x = a.i("x") - l;
    let mut y = a.i("y");
    if anchor.ends_with("right") {
        x -= w
    } else if matches!(anchor, "top" | "center" | "bottom" | "baseline") {
        x -= w / 2
    }
    if !anchor.starts_with("baseline") {
        y -= t;
        if anchor.starts_with("bottom") {
            y -= h
        } else if matches!(anchor, "left" | "center" | "right") {
            y -= h / 2
        }
    }
    let mut all = ink.clone();
    let mut shadow = Ink::new();
    let mut outline = Ink::new();
    if !a.s("shadow_color").is_empty() {
        for &(px, py) in ink.keys() {
            shadow.insert((px + a.i("shadow_dx"), py + a.i("shadow_dy")), 255);
        }
        all.extend(&shadow);
    }
    if !a.s("outline_color").is_empty() {
        let r = a.i("outline_width").max(1);
        ensure!(
            r <= 32 && ink.len() as i64 * (2 * r + 1).pow(2) <= 16_777_216,
            "Outline too large"
        );
        for &(px, py) in ink.keys() {
            for dx in -r..=r {
                for dy in -r..=r {
                    if a.b("outline_diagonal") || dx.abs() + dy.abs() <= r {
                        outline.insert((px + dx, py + dy), 255);
                    }
                }
            }
        }
        all.extend(&outline);
    }
    let [left, top, width, height] = bounds(&all);
    ensure!(
        width.max(height) <= 16384 && width * height <= 16777216,
        "Text too large"
    );
    let mut stamp = RgbaImage::new(width as u32, height as u32);
    for (group, key) in [
        (&shadow, "shadow_color"),
        (&outline, "outline_color"),
        (&ink, "color"),
    ] {
        if group.is_empty() {
            continue;
        }
        let col = drawing::color(a.s(key))?;
        for (&(px, py), &alpha) in group {
            let mut c = col;
            c[3] = (u16::from(alpha) * u16::from(c[3]) / 255) as u8;
            stamp.put_pixel((px - left) as u32, (py - top) as u32, Rgba(c));
        }
    }
    x += left;
    y += top;
    let tmp = tempfile::tempdir()?;
    let png = tmp.path().join("stamp.png");
    stamp.save(&png)?;
    let layer = a.s("layer_name");
    let (lookup, create) = if layer.is_empty() {
        (
            "local target=app.activeLayer or spr.layers[1]".into(),
            "if not target then print('ERROR:No layer to draw on') return end".into(),
        )
    } else {
        (
            format!("local target=find_layer(spr,\"{}\")", lua::esc(layer)),
            lua::render("text_layer", a, &lua::Vars::new())?,
        )
    };
    let file = a.s("filename");
    let stage = Stage::new(file, true)?;
    let vars = lua::Vars::from([
        ("safe_png", lua::esc(path(&png)?)),
        ("layer_lookup", lookup),
        ("create_layer", create),
        ("blit_x", x.to_string()),
        ("blit_y", y.to_string()),
        ("save", lua::save(&stage.tmp)?),
    ]);
    core::execute(file, &lua::render(n, a, &vars)?, true)?;
    stage.publish()?;
    Ok(format!(
        "Drew '{}' at ({x}, {y}), text box {w}x{h}, stamp {width}x{height}",
        a.s("text")
    ))
}
