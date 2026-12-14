use super::*;
use drawing::{color, hex};
fn numbers<const N: usize>(s: &str) -> Result<[i64; N]> {
    s.split(',')
        .map(|p| p.trim().parse::<i32>().map(i64::from))
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| anyhow::anyhow!("Expected {N} values"))
}
pub fn region(s: &str) -> Result<[i64; 4]> {
    if s.trim().is_empty() {
        return Ok([0; 4]);
    }
    let r = numbers::<4>(s).context("Invalid region: use x,y,w,h")?;
    ensure!(
        r[2] > 0 && r[3] > 0,
        "Invalid region: width and height must be > 0"
    );
    Ok(r)
}
pub fn frames(s: &str, total: Option<i64>, limit: usize) -> Result<Vec<i64>> {
    if s.trim().is_empty() {
        return Ok((1..=total.unwrap_or(0).min(limit as i64)).collect());
    }
    let mut out = vec![];
    for part in s.split(',') {
        let (l, r) = part.split_once('-').unwrap_or((part, part));
        let x = l.trim().parse::<i64>().context("Invalid frames")?;
        let y = r.trim().parse::<i64>().context("Invalid frames")?;
        ensure!(x <= y, "Invalid range");
        ensure!(x > 0 && total.is_none_or(|t| y <= t), "Frame out of range");
        ensure!(
            y - x < limit as i64 && out.len() + ((y - x) as usize) < limit,
            "Too many frames; show at most {limit}"
        );
        for i in x..=y {
            if !out.contains(&i) {
                out.push(i)
            }
        }
    }
    Ok(out)
}
fn rows(a: &V, raw: &str) -> Result<V> {
    const SYMS: &[u8] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789#$%&*+-=@^~!?:;<>/|_()[]{}";
    let mut chars = HashMap::new();
    let mut legend = json!({});
    let mut rows = vec![];
    for l in raw.lines().filter_map(|l| l.strip_prefix("ROW:")) {
        let mut row = String::new();
        for c in l.split_whitespace() {
            if c == "." {
                row.push('.');
                continue;
            }
            if !chars.contains_key(c) {
                let sym = *SYMS
                    .get(chars.len())
                    .context("Too many colours; read a smaller region")?
                    as char;
                chars.insert(c, sym);
                let col = color(c)?;
                legend[sym.to_string()] = if col[3] == 255 {
                    hex(col)
                } else {
                    format!("{}{:02X}", hex(col), col[3])
                }
                .into();
            }
            row.push(chars[c]);
        }
        rows.push(row);
    }
    ensure!(!rows.is_empty(), "No pixel data returned");
    Ok(
        json!({"x":a["x"],"y":a["y"],"width":a["width"],"height":a["height"],"rows":rows,"legend":legend}),
    )
}
fn layer(a: &V) -> V {
    if a.s("layer_name").is_empty() {
        V::Null
    } else {
        a["layer_name"].clone()
    }
}
fn lint(a: &V, raw: &str) -> Result<V> {
    let mut data = Vec::new();
    let mut w = 0;
    for row in raw.lines().filter_map(|s| s.strip_prefix("ROW:")) {
        let start = data.len();
        for c in row.split_whitespace() {
            data.push(if c == "." { [0; 4] } else { color(c)? });
        }
        let width = data.len() - start;
        ensure!(w == 0 || w == width, "Incomplete pixel row");
        w = width;
    }
    ensure!(w > 0, "No pixel data returned");
    let mut seen = vec![false; data.len()];
    let h = data.len() / w;
    let mut pieces = vec![];
    let mut orphans = vec![];
    let mut opaque = 0;
    for start in 0..data.len() {
        if seen[start] || data[start][3] == 0 {
            continue;
        }
        let mut stack = vec![start];
        seen[start] = true;
        let (mut x0, mut y0, mut x1, mut y1, mut size) = (w, h, 0, 0, 0);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            size += 1;
            opaque += 1;
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
            let (mut has, mut same) = (false, false);
            for yy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for xx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let j = yy * w + xx;
                    if i == j || data[j][3] == 0 {
                        continue;
                    }
                    has = true;
                    same |= data[i] == data[j];
                    if !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
            if has && !same {
                orphans.push((y, x, hex(data[i])))
            }
        }
        pieces.push((size, x0, y0, x1, y1));
    }
    pieces.sort_by_key(|p| std::cmp::Reverse(p.0));
    orphans.sort();
    let mut lone = vec![];
    let mut detached = vec![];
    for &(size, x, y, x1, y1) in pieces.iter().skip(1).rev() {
        if size == 1 {
            lone.push(json!({"x":x,"y":y}))
        } else {
            detached.push(json!({"x":x,"y":y,"width":x1-x+1,"height":y1-y+1,"pixels":size}))
        }
    }
    Ok(json!({
        "frame": a["frame_index"], "layer": layer(a), "opaque_pixels": opaque,
        "pieces": pieces.len(), "main_piece_pixels": pieces.first().map_or(0, |p| p.0),
        "detached_count": detached.len(), "detached": &detached[..detached.len().min(50)],
        "lone_pixel_count": lone.len(), "lone_pixels": &lone[..lone.len().min(50)],
        "orphan_pixel_count": orphans.len(),
        "orphan_pixels": orphans.iter().take(50).map(|(y,x,c)| json!({"x":x,"y":y,"color":c})).collect::<Vec<_>>()
    }))
}
pub fn report(n: &str, a: &V, out: &str) -> Result<Option<String>> {
    let lines = |prefix: &'static str| out.lines().filter_map(move |s| s.strip_prefix(prefix));
    let first = |p| lines(p).next().context("No data returned");
    let value = match n {
        "get_pixel_color" | "get_composite_pixel" => {
            let [r, g, b, a] = numbers(first("PIXEL:")?)?;
            return Ok(Some(format!(
                "#{r:02x}{g:02x}{b:02x} (r={r}, g={g}, b={b}, a={a})"
            )));
        }
        "get_pixels_rect" | "get_composite_rect" => {
            let mut pixels = vec![];
            for l in lines("PIXEL:") {
                let [x, y, r, g, b, a] = numbers(l)?;
                pixels.push(json!({"x":x,"y":y,"hex":format!("#{r:02x}{g:02x}{b:02x}"),"r":r,"g":g,"b":b,"a":a}));
            }
            ensure!(!pixels.is_empty(), "No pixel data returned");
            V::Array(pixels)
        }
        "get_tile_at" => {
            json!({"col":a["col"],"row":a["row"],"tile_index":first("TILE:")?.parse::<i64>()?})
        }
        "get_tilemap_info" => {
            let [tw, th, count, cols, rows] = numbers(first("INFO:")?)?;
            json!({"tile_width":tw,"tile_height":th,"tile_count":count,"map_cols":cols,"map_rows":rows})
        }
        "list_slices" => V::Array(
            lines("SLICE:")
                .map(serde_json::from_str)
                .collect::<Result<_, _>>()?,
        ),
        "extract_palette" => {
            let c: Vec<_> = lines("PALETTE:").collect();
            json!({"colors":c,"count":c.len()})
        }
        "get_bounds" => {
            let mut list = vec![];
            for l in lines("BOUNDS:") {
                let [f, x, y, w, h, empty] = numbers(l)?;
                list.push(if empty != 0 {
                    json!({"frame":f,"empty":true})
                } else {
                    json!({"frame":f,"x":x,"y":y,"width":w,"height":h})
                });
            }
            ensure!(!list.is_empty(), "No bounds data returned");
            json!({"layer":layer(a),"frames":list})
        }
        "compare_frames" => {
            let [count, total, x, y, x1, y1, changed] = numbers(first("DIFF:")?)?;
            let mut data = json!({
                "frame_a": a["frame_a"], "frame_b": a["frame_b"],
                "changed_pixels": count, "total_pixels": total,
                "percent_changed": (count as f64 * 10000. / total.max(1) as f64).round() / 100.
            });
            if changed != 0 {
                data["changed_bounds"] = json!({"x":x,"y":y,"width":x1-x+1,"height":y1-y+1});
            }
            if !layer(a).is_null() {
                data["layer"] = layer(a)
            }
            let [rx, ry, w, h] = region(a.s("region"))?;
            if w > 0 {
                data["region"] = json!({"x":rx,"y":ry,"width":w,"height":h})
            }
            data
        }
        "get_color_stats" => {
            let mut colors = vec![];
            for l in lines("COLOR:") {
                let (c, num) = l.split_once(',').context("Invalid color count")?;
                colors.push(json!({"color":c,"count":num.parse::<usize>()?}));
            }
            colors.sort_by_key(|v| std::cmp::Reverse(v.i("count")));
            colors.truncate(a.i("top") as usize);
            json!({"frame":a["frame_index"],"unique_colors":first("UNIQUE:")?.parse::<usize>()?,"opaque_pixels":first("OPAQUE:")?.parse::<usize>()?,"top_colors":colors})
        }
        "read_rows" => rows(a, out)?,
        "lint_sprite" => lint(a, out)?,
        _ => return Ok(None),
    };
    Ok(Some(value.to_string()))
}
