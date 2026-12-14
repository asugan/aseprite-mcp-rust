use super::*;
use lua::Vars;
use std::collections::BTreeMap;
type Color = [u8; 4];
pub fn color(s: &str) -> Result<Color> {
    let h = s.trim().trim_start_matches('#');
    ensure!(
        matches!(h.len(), 3 | 4 | 6 | 8) && h.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid color value: {s}"
    );
    let n = if h.len() < 5 { 1 } else { 2 };
    let mut c = [255; 4];
    for (i, b) in h.as_bytes().chunks(n).enumerate() {
        c[i] = u8::from_str_radix(std::str::from_utf8(b)?, 16)? * if n == 1 { 17 } else { 1 };
    }
    Ok(c)
}
pub fn hex([r, g, b, _]: Color) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
pub fn ramp(a: &V) -> Result<String> {
    let steps = a.i("steps");
    let range = a.f("lightness_range");
    ensure!((2..=16).contains(&steps), "steps must be between 2 and 16");
    ensure!(
        (0.0..=1.).contains(&range),
        "lightness_range must be between 0 and 1"
    );
    let [r, g, b, _] = color(a.s("base_color"))?.map(|v| v as f64 / 255.);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let l = (max + min) / 2.;
    let s = if d == 0. {
        0.
    } else {
        d / (1. - (2. * l - 1.).abs())
    };
    let h = if d == 0. {
        0.
    } else if max == r {
        (g - b) / d
    } else if max == g {
        2. + (b - r) / d
    } else {
        4. + (r - g) / d
    };
    let mut colors = vec![];
    for i in 0..steps {
        let t = i as f64 / (steps - 1) as f64 - 0.5;
        let h = h - t * a.f("hue_shift_degrees") / 60.;
        let l = (l + t * range).clamp(0., 1.);
        let s = (s - t * 0.15).clamp(0., 1.);
        let channel = |n: f64| {
            let k = (n + h * 2.).rem_euclid(12.);
            ((l - s * l.min(1. - l) * (k - 3.).min(9. - k).clamp(-1., 1.)) * 255.).round_ties_even()
                as u8
        };
        colors.push(hex([channel(0.), channel(8.), channel(4.), 255]));
    }
    Ok(json!(colors).to_string())
}
// Row-major order enables horizontal run compression before crossing the CLI boundary.
type Pixels = BTreeMap<(i64, i64), Color>;
fn rows(a: &V, p: &mut Pixels) -> Result<String> {
    let rows = a.list("rows");
    ensure!(!rows.is_empty(), "Invalid rows: give at least one row");
    let mut legend = HashMap::new();
    for (k, c) in a["legend"].as_object().context("Invalid legend")? {
        ensure!(
            k.chars().count() == 1,
            "Invalid legend key: keys must be single characters"
        );
        if !c.is_null() && c != "" {
            legend.insert(
                k.chars().next().unwrap(),
                color(c.as_str().unwrap_or_default())?,
            );
        }
    }
    let mut missing = BTreeMap::new();
    let width = rows[0].as_str().unwrap().chars().count();
    ensure!(
        width * rows.len() <= 1_000_000,
        "Invalid rows: too many pixels"
    );
    for (y, row) in rows.iter().enumerate() {
        let row = row.as_str().unwrap();
        ensure!(
            row.chars().count() == width,
            "Invalid rows: row {} has a different width",
            y + 1
        );
        for (x, c) in row.chars().enumerate() {
            if let Some(col) = legend.get(&c) {
                p.insert((y as i64 + a.i("y"), x as i64 + a.i("x")), *col);
            } else if c != '.' && c != ' ' {
                *missing.entry(c).or_insert(0) += 1;
            }
        }
    }
    ensure!(!p.is_empty(), "Invalid rows: nothing to draw");
    let mut msg = format!(
        "Drew {} pixels ({width}x{} rows at {},{})",
        p.len(),
        rows.len(),
        a.i("x"),
        a.i("y")
    );
    if !missing.is_empty() {
        msg.push_str(". Skipped characters missing from the legend: ");
        for (ch, count) in missing {
            msg.push_str(&format!("'{ch}' ({count} px) "));
        }
    }
    Ok(msg)
}
fn iso(a: &V, p: &mut Pixels) -> Result<String> {
    let (w, h, d, x) = (a.i("w"), a.i("h"), a.i("d"), a.i("x"));
    let y = a.i("y") - a.i("z") - h;
    ensure!(
        w >= 1 && d >= 1 && h >= 0,
        "w and d must be >= 1 and h >= 0"
    );
    ensure!(
        w + d + h <= 16384 && 4 * w * d + 2 * (w + d + 1) * (h + 1) <= 1_000_000,
        "Invalid box size"
    );
    let face = |k| color(a.s(k)).with_context(|| format!("Invalid color value for {k}"));
    let (top, left, right) = (face("top")?, face("left")?, face("right")?);
    for k in 0..=w + d {
        let l = x - 2 * d + 2 * (k - d).abs();
        let r = x + 1 + 2 * w - 2 * (k - w).abs();
        for px in l..=r {
            p.insert((y + k, px), top);
        }
    }
    let split = x + 2 * w - 2 * d;
    for px in x - 2 * d..=x + 2 * w + 1 {
        let (bottom, c) = if px <= split {
            (y + d + (px - x + 2 * d) / 2, left)
        } else {
            (y + w + d - (px - split) / 2, right)
        };
        for i in 1..=h {
            p.insert((bottom + i, px), c);
        }
    }
    Ok(format!(
        "Isometric box drawn: covers x {}-{}, y {y}-{}",
        x - 2 * d,
        x + 2 * w + 1,
        y + w + d + h
    ))
}
fn paint(n: &str, a: &V, v: &mut Vars) -> Result<String> {
    let mut p = Pixels::new();
    let mut msg = if n == "draw_rows" {
        rows(a, &mut p)?
    } else {
        iso(a, &mut p)?
    };
    if !a.s("outline").is_empty() {
        let c = color(a.s("outline"))?;
        let mut edge = Pixels::new();
        for (&(y, x), px) in &p {
            if px[3] == 0 {
                continue;
            }
            for k in [(y, x - 1), (y, x + 1), (y - 1, x), (y + 1, x)] {
                if !p.contains_key(&k) {
                    edge.insert(k, c);
                }
            }
        }
        msg.push_str(&format!(" and a {} px outline", edge.len()));
        p.append(&mut edge);
    }
    let mut indices = HashMap::new();
    let mut palette = vec![];
    let mut runs = vec![];
    let mut it = p.into_iter().peekable();
    while let Some(((y, x), col)) = it.next() {
        let index = indices.entry(col).or_insert_with(|| {
            let [r, g, b, a] = col;
            palette.push(format!("Color({r},{g},{b},{a})"));
            palette.len()
        });
        let mut end = x;
        while it
            .next_if(|&((yy, xx), c)| yy == y && xx == end + 1 && c == col)
            .is_some()
        {
            end += 1;
        }
        runs.push(format!("{{{y},{x},{end},{index}}}"));
    }
    v.insert("palette_lua", palette.join(","));
    v.insert("runs_lua", runs.join(",\n"));
    Ok(msg)
}
pub fn prepare(n: &str, a: &V, v: &mut Vars) -> Result<String> {
    let (x, y, w, h) = (a.i("x"), a.i("y"), a.i("width"), a.i("height"));
    if matches!(n, "draw_rows" | "draw_iso_box") {
        return paint(n, a, v);
    }
    if let Some(s) = a["color"].as_str() {
        for (k, c) in ["r", "g", "b", "a"].into_iter().zip(color(s)?) {
            v.insert(k, c.to_string());
        }
    }
    match n {
        "draw_pixels" | "draw_pixels_at" | "draw_on_tile" => {
            let tile = n == "draw_on_tile";
            if tile {
                ensure!(a.i("tile_index") >= 1, "tile_index must be >= 1");
                ensure!(!a.list("pixels").is_empty(), "Pixels list cannot be empty");
            }
            let mut puts = String::new();
            for px in a.list("pixels") {
                let (x, y) = (px.i("x"), px.i("y"));
                let [r, g, b, alpha] =
                    color(
                        px["color"]
                            .as_str()
                            .unwrap_or(if tile { "" } else { "#000000" }),
                    )?;
                if tile {
                    puts.push_str(&format!(
                        "put(img,{x},{y},app.pixelColor.rgba({r},{g},{b},255))\n"
                    ));
                } else {
                    puts.push_str(&format!(
                        "img:putPixel({x}-cox,{y}-coy,Color({r},{g},{b},{alpha}))\n"
                    ));
                }
            }
            v.insert("puts_lua", puts);
        }
        "draw_circle" | "draw_circle_at" | "draw_rectangle" | "draw_rectangle_at"
        | "draw_ellipse_at" => {
            let rect = n.contains("rectangle");
            let tool = if rect { "rectangle" } else { "ellipse" };
            let fill = if a.b("fill") { "filled_" } else { "" };
            v.insert("shape", format!("\"{fill}{tool}\""));
            if rect {
                v.insert("x2", (x + w - 1).to_string());
                v.insert("y2", (y + h - 1).to_string());
            } else {
                let (cx, cy) = (a.i("center_x"), a.i("center_y"));
                let (rx, ry) = if a.get("radius").is_some() {
                    (a.i("radius"), a.i("radius"))
                } else {
                    (a.i("radius_x"), a.i("radius_y"))
                };
                ensure!(rx > 0 && ry > 0, "Radii must be > 0");
                for (k, i) in [
                    ("left", cx - rx),
                    ("right", cx + rx),
                    ("top", cy - ry),
                    ("bottom", cy + ry),
                ] {
                    v.insert(k, i.to_string());
                }
            }
        }
        "draw_polygon" | "draw_path" => {
            let points = a.list("points");
            ensure!(
                points.len() >= if n == "draw_polygon" { 3 } else { 2 },
                "Invalid number of points"
            );
            let mut pts = vec![];
            for p in points {
                ensure!(
                    p.get("x").is_some() && p.get("y").is_some(),
                    "Invalid point"
                );
                pts.push(format!("{{x={},y={}}}", p.i("x"), p.i("y")));
            }
            v.insert("points_lua", pts.join(","));
        }
        "apply_gradient_rect"
        | "replace_color"
        | "apply_dither_pattern"
        | "apply_dither_gradient" => {
            let (src, dst) = match n {
                "replace_color" => ("from_color", "to_color"),
                "apply_dither_pattern" => ("color_a", "color_b"),
                _ => ("color_start", "color_end"),
            };
            let [r, g, b, alpha] = color(a.s(src))?;
            let [r2, g2, b2, a2] = color(a.s(dst))?;
            for (k, c) in [
                ("sr", r),
                ("sg", g),
                ("sb", b),
                ("sa", alpha),
                ("er", r2),
                ("eg", g2),
                ("eb", b2),
                ("ea", a2),
                ("dr", r2),
                ("dg", g2),
                ("db", b2),
                ("r1", r),
                ("g1", g),
                ("b1", b),
                ("r2", r2),
                ("g2", g2),
                ("b2", b2),
            ] {
                v.insert(k, c.to_string());
            }
            ensure!(
                (0.0..=1.).contains(&a.f("density")),
                "density must be between 0 and 1"
            );
            let horizontal = a.b("horizontal");
            v.insert(
                "axis",
                if horizontal {
                    format!("px - {x}")
                } else {
                    format!("py - {y}")
                },
            );
            v.insert("span", if horizontal { w } else { h }.to_string());
        }
        "get_pixels_rect" | "get_composite_rect" => {
            ensure!(w * h <= 262144, "Invalid region: too many pixels");
            v.insert("x_end", (x + w - 1).to_string());
            v.insert("y_end", (y + h - 1).to_string());
        }
        _ => (),
    }
    Ok(String::new())
}
