use super::*;
use crate::core::{Stage, execute, path};
use drawing::color;
include!(concat!(env!("OUT_DIR"), "/templates.rs"));
static PRESETS: LazyLock<V> =
    LazyLock::new(|| serde_json::from_str(include_str!("presets.json")).unwrap());
static MATRICES: LazyLock<V> =
    LazyLock::new(|| serde_json::from_str(include_str!("matrices.json")).unwrap());
static BATCH: LazyLock<Vec<String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("batch.json")).unwrap());
pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\0', "\\000")
}
pub fn names(list: &[V]) -> String {
    list.iter()
        .map(|s| format!("\"{}\"", esc(s.as_str().unwrap_or_default())))
        .collect::<Vec<_>>()
        .join(",")
}
pub fn save(p: &Path) -> Result<String> {
    Ok(format!("spr:saveAs(\"{}\")", esc(path(p)?)))
}
// Only Rust-built expressions enter Vars. User strings are escaped once, never re-interpolated.
pub type Vars = HashMap<&'static str, String>;
pub fn render(name: &str, a: &V, vars: &Vars) -> Result<String> {
    let mut parts = template(name)
        .with_context(|| format!("Missing template {name}"))?
        .split("@@");
    let mut out = String::from(parts.next().unwrap());
    while let Some(k) = parts.next() {
        if let Some(v) = vars.get(k) {
            out.push_str(v)
        } else if k.chars().all(|c| c == '_' || c.is_ascii_uppercase()) {
            out.push_str(template(k).context("Missing Lua helper")?)
        } else {
            match a.get(k).with_context(|| format!("Missing {k} in {name}"))? {
                V::Null => out.push_str("nil"),
                V::String(s) => out.push_str(&esc(s)),
                v if v.is_number() || v.is_boolean() => out.push_str(&v.to_string()),
                _ => bail!("Invalid {k}"),
            }
        }
        out.push_str(parts.next().context("Unclosed template slot")?);
    }
    Ok(out)
}
pub fn simple(name: &str, a: &V) -> Result<String> {
    execute(a.s("filename"), &render(name, a, &Vars::new())?, true)
}
fn quality(a: &V, v: &mut Vars) -> Result<()> {
    ensure!(
        a.i("start_frame") >= 1
            && (a["end_frame"].is_null() || a.i("end_frame") >= a.i("start_frame")),
        "Invalid frame range"
    );
    ensure!(
        a.i("max_overlaps") >= 0 && a.i("max_out_of_range") >= 0,
        "Max limits must be >= 0"
    );
    ensure!(
        matches!(
            a.s("out_of_range_action"),
            "" | "set_opacity_zero" | "none" | "delete_cels"
        ),
        "Unsupported out_of_range_action"
    );
    for (k, slot) in [
        ("layer_order", "order_lua"),
        ("ensure_layers", "ensure_lua"),
    ] {
        let l = a.list(k);
        v.insert(
            slot,
            if l.is_empty() {
                "nil".into()
            } else {
                format!("{{{}}}", names(l))
            },
        );
    }
    let mut pairs = String::from("{");
    for pair in a.list("overlap_pairs") {
        if let Some((x, y)) = pair.as_str().unwrap_or_default().split_once([',', ':']) {
            pairs.push_str(&format!("{{\"{}\",\"{}\"}},", esc(x.trim()), esc(y.trim())))
        }
    }
    pairs.push('}');
    v.insert("pairs_lua", pairs);
    let mut ranges = String::from("{");
    for item in a.list("layer_frame_ranges") {
        if let Some((name, spans)) = item.as_str().unwrap_or_default().split_once(':') {
            let mut valid = String::new();
            for span in spans.split(',') {
                if let Some((x, y)) = span.trim().split_once('-')
                    && let (Ok(x), Ok(y)) = (x.trim().parse::<u32>(), y.trim().parse::<u32>())
                    && x > 0
                    && y >= x
                {
                    valid.push_str(&format!("{{{x},{y}}},"));
                }
            }
            if !valid.is_empty() {
                ranges.push_str(&format!("[\"{}\"]={{{valid}}},", esc(name.trim())));
            }
        }
    }
    ranges.push('}');
    v.insert("ranges_lua", ranges);
    Ok(())
}
fn native(n: &str, a: &V) -> Result<String> {
    let cmd = match n {
        "outline_native" => {
            let [r, g, b, _] = color(a.s("color"))?;
            let (p, m) = (a.s("place"), a.s("matrix"));
            ensure!(
                matches!(p, "outside" | "inside") && matches!(m, "circle" | "square"),
                "Invalid place or matrix"
            );
            format!("Outline{{ui=false,color=Color({r},{g},{b},255),place=\"{p}\",matrix=\"{m}\"}}")
        }
        "adjust_hsl_native" => format!(
            "HueSaturation{{ui=false,hue={},saturation={},lightness={},alpha=0}}",
            a.i("hue"),
            a.i("saturation"),
            a.i("lightness")
        ),
        "adjust_brightness_contrast" => format!(
            "BrightnessContrast{{ui=false,brightness={},contrast={}}}",
            a.i("brightness"),
            a.i("contrast")
        ),
        "invert_colors" => "InvertColor{ui=false}".into(),
        _ => {
            ensure!(
                MATRICES.as_array().unwrap().contains(&a["matrix"]),
                "Unknown matrix; call list_convolution_matrices"
            );
            format!(
                "ConvolutionMatrix{{ui=false,fromResource=\"{}\"}}",
                esc(a.s("matrix"))
            )
        }
    };
    let (w, h) = (a.i("width"), a.i("height"));
    if w > 0 && h > 0 {
        Ok(format!(
            "spr.selection=Selection(Rectangle({},{},{w},{h}))\napp.command.{cmd}\nspr.selection:deselect()",
            a.i("x"),
            a.i("y")
        ))
    } else {
        Ok(format!("app.command.{cmd}"))
    }
}
fn script_name(n: &str) -> &str {
    match n {
        "draw_rows" | "draw_iso_box" => "_paint_pixels",
        "read_rows" | "lint_sprite" => "_read_pixels",
        "outline_native"
        | "adjust_hsl_native"
        | "adjust_brightness_contrast"
        | "invert_colors"
        | "apply_convolution" => "native",
        "apply_palette_preset" => "set_palette",
        _ => n,
    }
}
fn compile(n: &str, a: &V, save: &str) -> Result<(String, String)> {
    let mut v = Vars::from([("save", save.to_owned())]);
    let mut message = String::new();
    for k in [
        "opacity",
        "start_opacity",
        "end_opacity",
        "tolerance",
        "out_of_range_opacity",
    ] {
        ensure!((0..=255).contains(&a.i(k)), "{k} must be between 0 and 255")
    }
    for (k, limit) in [
        ("hue", 180),
        ("hue_shift", 360),
        ("saturation", 100),
        ("saturation_shift", 100),
        ("lightness", 100),
        ("lightness_shift", 100),
        ("brightness", 100),
        ("contrast", 100),
    ] {
        ensure!(
            a.f(k).abs() <= limit as f64,
            "{k} must be -{limit}..{limit}"
        )
    }
    if a.get("width").is_some() && script_name(n) != "native" {
        let (w, h) = (a.i("width"), a.i("height"));
        ensure!(w > 0 && h > 0, "Width and height must be > 0");
        ensure!(
            w.max(h) <= 16384 && w * h <= 16777216,
            "Invalid dimensions: maximum 16 megapixels and 16384 per side"
        );
    }
    if a.get("easing").is_some() {
        let e = a.s("easing").trim().to_lowercase();
        ensure!(
            matches!(
                e.as_str(),
                "linear" | "ease_in" | "ease_out" | "ease_in_out" | "smoothstep"
            ),
            "Unsupported easing"
        );
        v.insert("easing", e);
    }
    if a.get("layer_names").is_some() || n == "validate_scene" {
        let layers = a.list(if n == "validate_scene" {
            "required_layers"
        } else {
            "layer_names"
        });
        ensure!(
            !layers.is_empty() || matches!(n, "audit_animation" | "animation_sanitize"),
            "Layer names list cannot be empty"
        );
        v.insert(
            "layers_lua",
            if layers.is_empty() {
                "nil".into()
            } else {
                format!("{{{}}}", names(layers))
            },
        );
    }
    match n {
        "add_frames" => {
            ensure!(
                (1..=1000).contains(&a.i("count")),
                "Invalid count: use 1-1000 frames"
            );
            let ms = a.i("duration_ms");
            v.insert(
                "duration_line",
                if ms > 0 {
                    format!("spr.frames[#spr.frames].duration = {ms}/1000.0")
                } else {
                    String::new()
                },
            );
        }
        "set_frame_duration" | "set_frame_duration_all" => {
            ensure!(a.i("duration_ms") > 0, "Duration must be > 0")
        }
        "duplicate_frame_range" => {
            ensure!((1..=1000).contains(&a.i("times")), "Times must be 1-1000")
        }
        "tween_cel_scale_eased" => {
            ensure!(
                a.f("start_scale") > 0. && a.f("end_scale") > 0.,
                "Scale must be > 0"
            );
            ensure!(
                matches!(a.s("anchor"), "topleft" | "center"),
                "Unsupported anchor"
            );
        }
        "set_tag" => {
            v.insert(
                "ani_dir",
                match a.s("direction") {
                    "forward" => "AniDir.FORWARD",
                    "reverse" => "AniDir.REVERSE",
                    "pingpong" => "AniDir.PING_PONG",
                    "pingpong_reverse" => "AniDir.PING_PONG_REVERSE",
                    _ => bail!("Unsupported direction"),
                }
                .into(),
            );
        }
        "set_onion_skin" => ensure!(
            a.i("before") >= 0 && a.i("after") >= 0,
            "Before/after must be >= 0"
        ),
        "create_slice" => ensure!(!a.s("name").is_empty(), "Slice name cannot be empty"),
        "rename_layer" => ensure!(!a.s("new_name").is_empty(), "New name cannot be empty"),
        "duplicate_layer" if a.s("new_name").is_empty() => {
            let copy = format!("{} copy", a.s("layer_name"));
            v.insert("new_name", esc(&copy));
            message = format!("Layer duplicated as '{copy}'");
        }
        "reorder_layer" => ensure!(a.i("position") >= 1, "Position must be >= 1"),
        "set_layer_blend_mode" => {
            let modes: V = serde_json::from_str(include_str!("blends.json"))?;
            v.insert(
                "blend",
                modes[&a.s("mode").to_lowercase()]
                    .as_str()
                    .context("Unknown blend mode")?
                    .into(),
            );
        }
        "flip_layer" => {
            ensure!(
                matches!(a.s("direction"), "horizontal" | "vertical"),
                "Invalid direction"
            );
            v.insert("flip_h", (a.s("direction") == "horizontal").to_string());
        }
        "rotate_layer" => {
            ensure!(
                matches!(a.i("angle"), 90 | 180 | 270),
                "angle must be 90, 180, or 270"
            );
            v.insert(
                "rotate_lua",
                template(&format!("rotate_{}", a.i("angle")))
                    .unwrap()
                    .into(),
            );
        }
        "copy_region" => {
            let f = a.i("target_frame_index");
            v.insert(
                "target_frame",
                if f < 1 { a.i("frame_index") } else { f }.to_string(),
            );
            if a.s("target_layer_name").is_empty() {
                v.insert("target_layer_name", esc(a.s("layer_name")));
            }
        }
        "set_palette" | "apply_palette_preset" => {
            let colors = if n == "set_palette" {
                a.list("colors")
            } else {
                PRESETS[&a.s("preset").to_lowercase()]
                    .as_array()
                    .context("Unknown preset")?
                    .as_slice()
            };
            ensure!(
                !colors.is_empty() && colors.len() <= 4096,
                "Invalid palette size"
            );
            let mut entries = String::new();
            for (i, c) in colors.iter().enumerate() {
                let [r, g, b, _] = color(c.as_str().unwrap_or_default())?;
                entries.push_str(&format!("pal:setColor({i},Color({r},{g},{b}))\n"));
            }
            v.insert("palette_size", colors.len().to_string());
            v.insert("palette_entries", entries);
            message = format!("Palette set with {} colors", colors.len());
        }
        "remap_colors_in_cel_range" => {
            let mut pairs = vec![];
            for m in a.list("mappings") {
                let [r, g, b, _] = color(m.s("from"))?;
                let [x, y, z, _] = color(m.s("to"))?;
                pairs.push(format!("{{{r},{g},{b},{x},{y},{z}}}"));
            }
            ensure!(!pairs.is_empty(), "Mappings list cannot be empty");
            v.insert("mapping_lua", pairs.join(","));
        }
        "set_color_mode" => {
            let mode = a.s("mode").to_lowercase();
            ensure!(
                matches!(mode.as_str(), "rgb" | "grayscale" | "indexed"),
                "Invalid color mode"
            );
            v.insert("mode", mode);
        }
        "extract_palette" => ensure!(
            (1..=256).contains(&a.i("max_colors")),
            "max_colors must be 1..256"
        ),
        "audit_animation" | "animation_sanitize" => quality(a, &mut v)?,
        "create_tilemap_layer" => ensure!(
            a.i("tile_width") > 0 && a.i("tile_height") > 0,
            "Tile dimensions must be > 0"
        ),
        "set_tiles" => {
            let t = a.list("tiles");
            ensure!(!t.is_empty(), "Tiles list cannot be empty");
            v.insert(
                "tiles_lua",
                t.iter()
                    .map(|x| format!("{{{},{},{}}}", x.i("col"), x.i("row"), x.i("tile_index")))
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        "get_bounds" | "compare_frames" | "read_rows" | "lint_sprite" => {
            v.insert("render_source", render("_render_source", a, &Vars::new())?);
            let (w, h) = (a.i("width"), a.i("height"));
            ensure!(w * h <= 16384, "Read at most 16384 pixels at a time");
            for (k, i) in [("w", w), ("h", h), ("x", a.i("x")), ("y", a.i("y"))] {
                v.insert(k, i.to_string());
            }
            v.insert(
                "picked_lua",
                analysis::frames(a.s("frames"), None, 1000)?
                    .iter()
                    .map(i64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        "get_color_stats" => ensure!(a.i("top") > 0, "top must be >= 1"),
        _ if script_name(n) == "native" => {
            v.insert("command", native(n, a)?);
        }
        _ => message = drawing::prepare(n, a, &mut v)?,
    }
    if a.get("region").is_some() {
        let [x, y, w, h] = analysis::region(a.s("region"))?;
        for (k, i) in [
            ("rx", x),
            ("ry", y),
            ("rw", w),
            ("rx_end", x + w - 1),
            ("ry_end", y + h - 1),
        ] {
            v.insert(k, i.to_string());
        }
    }
    Ok((render(script_name(n), a, &v)?, message))
}
fn batch(a: &V) -> Result<String> {
    let file = a.s("filename");
    core::header(Path::new(file))?;
    let ops = a.list("operations");
    ensure!(
        (1..=128).contains(&ops.len()) && a["operations"].to_string().len() <= 2_000_000,
        "Invalid batch: use 1-128 operations and at most 2 MB of arguments"
    );
    let stage = Stage::new(file, true)?;
    let mut script = String::from(template("batch_operations").unwrap());
    for (i, op) in ops.iter().enumerate() {
        let index = i + 1;
        let body = (|| -> Result<String> {
            let mut map = op.as_object().context("Invalid operation")?.clone();
            let ty = map.remove("type").context("Missing type")?;
            let mut n = ty.as_str().context("Invalid type")?;
            if n == "outline" {
                n = "outline_cel";
            }
            ensure!(
                BATCH.iter().any(|s| s == n) && !map.contains_key("filename"),
                "Invalid operation or filename override"
            );
            if n == "add_layer"
                && !map.contains_key("layer_name")
                && let Some(name) = map.remove("name")
            {
                map.insert("layer_name".into(), name);
            }
            map.insert("filename".into(), file.into());
            let args = arguments(n, V::Object(map))?;
            Ok(compile(n, &args, "")?.0)
        })()
        .with_context(|| format!("Failed to compile batch: Step {index}"))?;
        script.push_str(&format!(
            "if not step({index}, function(print)\n{body}\nend) then return end\n"
        ));
    }
    script.push_str(&save(&stage.tmp)?);
    execute(file, &script, true)?;
    stage.publish()?;
    Ok(format!("Applied {} operations to {file}", ops.len()))
}
pub fn run(session: &Session, n: &str, a: &V) -> Result<String> {
    let file = a.s("filename");
    match n {
        "list_batch_operations" => return Ok(serde_json::to_string(&*BATCH)?),
        "batch_operations" => return batch(a),
        "list_palette_presets" => return Ok(PRESETS.to_string()),
        "list_convolution_matrices" => return Ok(MATRICES.to_string()),
        "animation_workflow_guide" => {
            let g: V = serde_json::from_str(include_str!("guides.json"))?;
            let k = a.s("use_case").trim().to_lowercase();
            return Ok(g[&k].as_str().map(str::to_owned).unwrap_or_else(|| {
                g.s("other")
                    .replace("Use case: other", &format!("Use case: {k}"))
            }));
        }
        "generate_color_ramp" => return drawing::ramp(a),
        _ => (),
    }
    let mut dest = file.to_string();
    let mut source = file;
    let mut overwrite = true;
    match n {
        "create_canvas" => {
            source = "";
            overwrite = a.b("overwrite");
        }
        "copy_layers_between_sprites" => {
            source = "";
            dest = a.s("target_filename").into();
            ensure!(
                Path::new(&dest).is_file() && Path::new(a.s("source_filename")).is_file(),
                "File not found"
            );
        }
        "copy_sprite" => {
            dest = a.s("output_filename").into();
            if !dest.to_lowercase().ends_with(".aseprite") {
                dest.push_str(".aseprite")
            };
            overwrite = a.b("overwrite");
        }
        _ => (),
    }
    let writes = template(script_name(n))
        .context("Unknown template")?
        .contains("@@save@@")
        && (n != "set_layer" || a.b("create_if_missing"))
        && !a.b("report_only");
    let stage = writes.then(|| Stage::new(&dest, overwrite)).transpose()?;
    let publish = stage
        .as_ref()
        .map(|s| save(&s.tmp))
        .transpose()?
        .unwrap_or_default();
    let (mut script, msg) = compile(n, a, &publish)?;
    if n == "set_onion_skin" {
        return Ok(script);
    }
    if matches!(
        n,
        "draw_line" | "draw_pixels" | "draw_rectangle" | "draw_circle" | "fill_area"
    ) {
        let sel = session
            .selections
            .lock()
            .unwrap()
            .get(&core::key(file)?)
            .cloned()
            .unwrap_or_default();
        script = render(
            "_selected",
            &json!({"layer":sel.layer,"frame_index":sel.frame.max(1)}),
            &Vars::new(),
        )? + &script;
    }
    let out = execute(source, &script, true)?;
    if let Some(stage) = stage
        && (n != "animation_sanitize" || stage.tmp.exists())
    {
        stage.publish()?;
    }
    if !msg.is_empty() {
        return Ok(msg);
    }
    if let Some(report) = analysis::report(n, a, &out)? {
        return Ok(report);
    }
    let count = out
        .lines()
        .find_map(|l| l.strip_prefix("COUNT:"))
        .unwrap_or("?");
    Ok(match n {
        "create_canvas" => format!("Canvas created successfully: {dest}"),
        "copy_sprite" => format!("Sprite copied to {dest}"),
        "copy_layers_between_sprites" => {
            let missing = out
                .lines()
                .find_map(|l| l.strip_prefix("MISSING:"))
                .map(|s| format!(" (skipped missing layers: {s})"))
                .unwrap_or_default();
            format!("Layers copied to {dest}{missing}")
        }
        "erase_color" => format!("Erased {count} pixels in {file}"),
        "replace_color" => format!("Replaced {count} pixels in {file}"),
        "quantize_to_palette" => format!("Quantized {count} pixels to the palette in {file}"),
        "get_sprite_info" | "validate_scene" | "get_palette" | "audit_animation"
        | "animation_sanitize" => out,
        _ => format!("{n} completed successfully: {dest}"),
    })
}
