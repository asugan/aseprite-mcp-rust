use super::*;
use crate::core::{Stage, header, path};
use image::RgbaImage;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs};

fn info(p: &Path) -> Result<V> {
    let [width, height, frames] = header(p)?;
    Ok(json!({"width":width,"height":height,"frames":frames}))
}
fn read(p: &Path) -> Result<V> {
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
fn digest(p: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut fs::File::open(p)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}
fn capture(p: &Path, root: &Path, label: &str) -> Result<V> {
    ensure!(
        core::is_sprite(p) && label.chars().count() <= 200,
        "Invalid sprite or label"
    );
    let rev = core::revision(p)?;
    let mut data = info(p)?;
    fs::create_dir_all(root)?;
    let temp = tempfile::tempdir_in(root)?;
    let copy = temp.path().join("sprite.aseprite");
    fs::copy(p, &copy)?;
    ensure!(
        rev == core::revision(p)?,
        "Sprite changed while taking snapshot"
    );
    let id = uuid::Uuid::new_v4().simple().to_string();
    data["id"] = json!(id);
    data["label"] = json!(label);
    data["created"] =
        json!(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, false));
    data["sha256"] = digest(&copy)?.into();
    fs::write(temp.path().join("info.json"), data.to_string())?;
    fs::rename(temp.path(), root.join(id))?;
    Ok(data)
}
fn valid_id(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}
pub fn snapshot_root() -> Result<PathBuf> {
    Ok(match std::env::var_os("ASEPRITE_SNAPSHOT_DIR") {
        Some(s) => PathBuf::from(s),
        None => std::env::home_dir()
            .context("Home directory not found")?
            .join(".aseprite-mcp")
            .join("snapshots"),
    })
}
fn snapshot(n: &str, a: &V) -> Result<V> {
    let file = a.s("filename");
    let p = Path::new(file);
    let root = snapshot_root()?.join(format!(
        "{:x}",
        Sha256::digest(core::key(file)?.as_os_str().as_encoded_bytes())
    ));
    let load = |id: &str| -> Result<PathBuf> {
        ensure!(valid_id(id), "Invalid snapshot ID");
        let dir = root.join(id);
        let meta = read(&dir.join("info.json"))?;
        let copy = dir.join("sprite.aseprite");
        ensure!(
            meta["id"] == id && meta["sha256"] == digest(&copy)?,
            "Snapshot checksum mismatch"
        );
        header(&copy)?;
        Ok(copy)
    };
    if n == "create_snapshot" {
        return capture(p, &root, a.s("label"));
    }
    if n == "list_snapshots" {
        let mut entries = vec![];
        if root.exists() {
            for e in fs::read_dir(root)? {
                let e = e?;
                if valid_id(&e.file_name().to_string_lossy()) {
                    entries.push(read(&e.path().join("info.json"))?);
                }
            }
        }
        entries.sort_by(|a, b| b.s("created").cmp(a.s("created")));
        return Ok(V::Array(entries));
    }
    let id = a.s("snapshot_id");
    let copy = load(id)?;
    if n == "restore_snapshot" {
        ensure!(core::is_sprite(p), "Invalid snapshot target");
        let st = Stage::new(p, true)?;
        let undo = if p.exists() {
            capture(p, &root, &format!("Before restore {id}"))?["id"].clone()
        } else {
            V::Null
        };
        fs::copy(copy, &st.tmp)?;
        st.publish()?;
        return Ok(json!({"restored":id,"undo_id":undo}));
    }
    let b = if a.s("other_id").is_empty() {
        p.to_owned()
    } else {
        load(a.s("other_id"))?
    };
    let i = a.i("frame_index");
    let (left, right) = (info(&copy)?, info(&b)?);
    ensure!(
        (1..=left.i("frames").min(right.i("frames"))).contains(&i),
        "Frame must exist in both versions"
    );
    let mut data =
        json!({"identical":digest(&copy)?==digest(&b)?,"left":left,"right":right,"frame":i});
    if left["width"] != right["width"] || left["height"] != right["height"] {
        data["changed_pixels"] = V::Null;
        data["reason"] = "canvas size changed".into();
    } else {
        let images = |p: &Path| imaging::render(path(p)?, "", i, i);
        let change = delta(&images(&copy)?[&i].0, &images(&b)?[&i].0);
        data["changed_pixels"] = change["changed_pixels"].clone();
        data["bounds"] = change["bounds"].clone();
    }
    Ok(data)
}
fn bounds(
    im: &RgbaImage,
    predicate: impl Fn(u32, u32, [u8; 4]) -> bool,
) -> (usize, Option<[u32; 4]>) {
    let mut rect = [im.width(), im.height(), 0, 0];
    let mut count = 0;
    for (x, y, p) in im.enumerate_pixels() {
        if predicate(x, y, p.0) {
            count += 1;
            rect[0] = rect[0].min(x);
            rect[1] = rect[1].min(y);
            rect[2] = rect[2].max(x + 1);
            rect[3] = rect[3].max(y + 1);
        }
    }
    (count, (count > 0).then_some(rect))
}
fn delta(a: &RgbaImage, b: &RgbaImage) -> V {
    let (count, rect) = bounds(a, |x, y, p| b.get_pixel(x, y).0 != p);
    json!({"changed_pixels":count,"bounds":rect})
}
fn motion(n: &str, a: &V) -> Result<V> {
    let (first, last, dir) = imaging::clip(a)?;
    let frames = imaging::render(a.s("filename"), a.s("layer_name"), first, last)?;
    if n == "check_loop_continuity" {
        let ratio = a.f("max_jump_ratio");
        ensure!(
            first < last && ratio > 0. && ratio <= 1000. && a.i("min_changed_pixels") > 0,
            "Choose a clip with at least two frames and positive thresholds"
        );
        let mut order: Vec<_> = frames.keys().copied().collect();
        if dir.contains("reverse") {
            order.reverse()
        }
        if dir.contains("pingpong") {
            order.extend_from_within(1..order.len() - 1);
            order[(last - first + 1) as usize..].reverse()
        }
        let diff = |x, y| delta(&frames[&x].0, &frames[&y].0);
        let mut changes: Vec<_> = order
            .windows(2)
            .map(|w| diff(w[0], w[1]).i("changed_pixels"))
            .collect();
        changes.sort();
        let mid = changes.len() / 2;
        let typical = (changes[mid] + changes[(changes.len() - 1) / 2]) as f64 / 2.;
        let (x, y) = (*order.last().unwrap(), order[0]);
        let seam = diff(x, y);
        let changed = seam.i("changed_pixels");
        return Ok(json!({
            "seam": seam, "from_frame": x, "to_frame": y, "direction": dir,
            "median_changed_pixels": typical, "duplicate_endpoints": changed == 0,
            "duration_ms": [frames[&x].1, frames[&y].1],
            "warning": changed >= a.i("min_changed_pixels") && changed as f64 > typical * ratio
        }));
    }
    let tolerance = a.f("tolerance_px");
    let travel = a.f("travel_x_per_frame");
    ensure!(
        !a.s("layer_name").is_empty()
            && (0.0..=16384.).contains(&tolerance)
            && travel.abs() <= 16384.,
        "Specify a foot layer and finite pixel tolerances"
    );
    let ground = if a["ground_y"].is_null() {
        frames
            .values()
            .filter_map(|(im, _)| {
                bounds(im, |_, _, c| c[3] > 0)
                    .1
                    .map(|r| i64::from(r[3]) - 1)
            })
            .max()
            .context("No visible foot pixels")?
    } else {
        a.i("ground_y")
    };
    let height = a.i("contact_height");
    ensure!(
        (0..frames[&first].0.height() as i64).contains(&ground)
            && (1..=ground + 1).contains(&height),
        "Ground or contact band outside canvas"
    );
    let mut contacts = vec![];
    let mut slips = vec![];
    let mut previous: Option<f64> = None;
    let mut insufficient = true;
    for (i, (im, _)) in frames {
        if let Some(r) = bounds(&im, |_, y, c| {
            c[3] > 0 && (ground + 1 - height..=ground).contains(&i64::from(y))
        })
        .1
        {
            let x = (r[0] + r[2] - 1) as f64 / 2.;
            contacts.push(json!([i, x]));
            if let Some(prev) = previous {
                insufficient = false;
                let drift = x - prev + travel;
                if drift.abs() > tolerance {
                    slips.push(json!({"from":i-1,"to":i,"drift_px":drift}));
                }
            }
            previous = Some(x);
        } else {
            previous = None;
        }
    }
    Ok(
        json!({"ground_y":ground,"contacts":contacts,"slips":slips,"warning":!slips.is_empty(),"insufficient_contacts":insufficient}),
    )
}
fn transform(file: &str, dest: &Path, kind: &str, a: &V) -> Result<Stage> {
    ensure!(
        core::is_sprite(dest) && core::key(file)? != core::key(path(dest)?)?,
        "Choose a different .aseprite output"
    );
    let st = Stage::new(dest, a.b("overwrite"))?;
    let body = match kind {
        "original" => {
            fs::copy(file, &st.tmp)?;
            return Ok(st);
        }
        "vertical" | "horizontal" => {
            format!("app.command.Flip{{target=\"sprite\",orientation=\"{kind}\"}}")
        }
        "cw" | "ccw" | "half_turn" => format!(
            "app.command.Rotate{{target=\"sprite\",angle={}}}",
            match kind {
                "cw" => 90,
                "ccw" => -90,
                _ => 180,
            }
        ),
        "recolor" if a.get("mappings").is_some() => {
            let mappings = a["mappings"].as_object().context("Invalid mappings")?;
            ensure!(
                (1..=256).contains(&mappings.len()) && a["layers"] != json!([]),
                "Invalid color pairs or layers"
            );
            let mut pairs = vec![];
            for (k, v) in mappings {
                let [r, g, b, _] = drawing::color(k)?;
                let [x, y, z, _] = drawing::color(v.as_str().unwrap_or_default())?;
                pairs.push(format!("[pc.rgba({r},{g},{b},255)]={{{x},{y},{z}}}"));
            }
            let vars = lua::Vars::from([
                ("pairs", pairs.join(",")),
                ("names", lua::names(a.list("layers"))),
            ]);
            format!(
                "{}\n{}",
                include_str!("../lua/FIND_LAYER.lua"),
                lua::render("recolor_character", a, &vars)?
            )
        }
        _ => bail!("Invalid transform"),
    };
    core::execute(
        file,
        &format!(
            "local spr=app.activeSprite\n{body}\n{}",
            lua::save(&st.tmp)?
        ),
        true,
    )?;
    header(&st.tmp)?;
    Ok(st)
}
fn variants(a: &V) -> Result<V> {
    let file = a.s("filename");
    header(Path::new(file))?;
    let stem = Path::new(file).file_stem().unwrap().to_string_lossy();
    let defaults = json!({"right":"original","left":"horizontal"});
    let variants = a["variants"]
        .as_object()
        .unwrap_or(defaults.as_object().unwrap());
    ensure!((1..=16).contains(&variants.len()), "Supply 1-16 variants");
    let mut outputs = json!({});
    let mut staged = vec![];
    for (label, kind) in variants {
        ensure!(
            (1..=64).contains(&label.len())
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')),
            "Invalid direction name"
        );
        let dest = Path::new(a.s("output_directory")).join(format!("{stem}_{label}.aseprite"));
        staged.push(transform(
            file,
            &dest,
            kind.as_str().unwrap_or_default(),
            a,
        )?);
        outputs[label] = json!(dest);
    }
    for st in staged {
        st.publish()?;
    }
    Ok(outputs)
}
fn style(mut rules: V) -> Result<V> {
    let props = &entry("save_style_profile").unwrap().schema["$defs"]["Style"]["properties"];
    let mut palette = vec![];
    for v in rules.list("palette") {
        let c = v.as_str().context("Invalid color")?.to_uppercase();
        ensure!(c.starts_with('#') && c.len() == 7, "Expected #RRGGBB");
        drawing::color(&c)?;
        if !palette.contains(&c) {
            palette.push(c);
        }
    }
    rules["palette"] = json!(palette);
    if let Some(obj) = props.as_object() {
        for (k, p) in obj {
            if rules.get(k).is_none() && p.get("default").is_some() {
                rules[k] = p["default"].clone();
            }
        }
    }
    Ok(rules)
}
fn validate(file: &str, profile: &str) -> Result<V> {
    let args = arguments(
        "save_style_profile",
        json!({"profile_filename":profile,"rules":read(Path::new(profile))?}),
    )?;
    let rules = style(args["rules"].clone())?;
    let meta = info(Path::new(file))?;
    let mut issues = vec![];
    for k in ["width", "height"] {
        if !rules[k].is_null() && rules[k] != meta[k] {
            issues.push(json!({"rule":k,"expected":rules[k],"actual":meta[k]}));
        }
    }
    let mut colors = BTreeSet::new();
    let mut allowed = BTreeSet::new();
    for c in rules.list("palette") {
        allowed.insert(drawing::color(c.as_str().unwrap())?);
    }
    for (frame, (im, _)) in imaging::render(file, "", 1, meta.i("frames"))? {
        let mut unexpected = BTreeSet::new();
        let mut soft = false;
        if let Some(r) = bounds(&im, |_, _, c| c[3] > 0).1
            && i64::from(
                r[0].min(r[1])
                    .min(im.width() - r[2])
                    .min(im.height() - r[3]),
            ) < rules.i("padding")
        {
            issues.push(json!({"rule":"padding","frame":frame,"bounds":r}));
        }
        for p in im.pixels().filter(|p| p[3] > 0) {
            let mut c = p.0;
            soft |= c[3] != 255;
            c[3] = 255;
            if colors.len() <= 256 {
                colors.insert(c);
            }
            if !allowed.is_empty() && !allowed.contains(&c) && unexpected.len() < 16 {
                unexpected.insert(drawing::hex(c));
            }
        }
        if soft && rules.b("hard_alpha") {
            issues.push(json!({"rule":"hard_alpha","frame":frame}));
        }
        if !unexpected.is_empty() {
            issues.push(json!({"rule":"palette","frame":frame,"examples":unexpected}));
        }
    }
    if colors.len() as i64 > rules.i("max_colors") {
        issues.push(json!({"rule":"max_colors","limit":rules["max_colors"]}));
    }
    Ok(json!({"valid":issues.is_empty(),"issues":issues,"notes":rules["notes"]}))
}
fn pack(a: &V) -> Result<String> {
    let dest = std::path::absolute(a.s("output_directory"))?;
    ensure!(
        !dest.exists() && !dest.is_symlink(),
        "Choose a new directory"
    );
    let files = a.list("filenames");
    ensure!(
        (1..=100).contains(&files.len()) && (0..=256).contains(&a.i("padding")),
        "Invalid sprite count or spacing"
    );
    let parent = dest.parent().context("Invalid destination")?;
    fs::create_dir_all(parent)?;
    let tmp = tempfile::tempdir_in(parent)?;
    let root = tmp.path().join("pack");
    fs::create_dir(&root)?;
    let mut names = BTreeSet::new();
    let mut inputs = vec![];
    for f in files {
        let f = f.as_str().context("Invalid file")?;
        let name = Path::new(f)
            .file_stem()
            .context("Invalid filename")?
            .to_string_lossy()
            .into_owned();
        ensure!(
            !name.eq_ignore_ascii_case("manifest") && names.insert(name.to_lowercase()),
            "Duplicate or reserved name: {name}"
        );
        inputs.push((name, f));
    }
    let assets = inputs.par_iter().map(|(name, file)| -> Result<_> {
        let mut entry = info(Path::new(file))?;
        let profile = a.s("profile_filename");
        if !profile.is_empty() {
            let report = validate(file, profile)?;
            ensure!(report.b("valid"), "{name} violates style: {}", report["issues"]);
        }
        let png = format!("{name}.png");
        let meta = format!("{name}.json");
        let args = arguments("export_spritesheet", json!({
            "filename": file, "output_filename": root.join(&png), "data_filename": root.join(&meta),
            "sheet_type": "rows", "padding": a["padding"], "list_tags": true
        }))?;
        export::run("export_spritesheet", &args)?;
        let data = read(&root.join(&meta))?;
        ensure!(data.list("frames").len() as i64 == entry.i("frames"), "Incomplete sheet: {name}");
        let out = lua::simple("list_slices", &args)?;
        let slices = out.lines().filter_map(|l| l.strip_prefix("SLICE:"))
            .map(serde_json::from_str::<V>).collect::<Result<Vec<_>, _>>()?;
        entry["hitboxes"] = V::Array(slices.iter().filter(|s|s.s("name").starts_with("hitbox:")).cloned().collect());
        entry["slices"] = V::Array(slices);
        entry["image"] = png.into();
        entry["data"] = meta.into();
        Ok((name.clone(), entry))
    }).collect::<Result<Vec<_>>>()?;
    let manifest = json!({"version":1,"assets":V::Object(assets.into_iter().collect())});
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    fs::rename(root, &dest)?;
    Ok(path(&dest.join("manifest.json"))?.into())
}
pub fn run(n: &str, a: &V) -> Result<String> {
    let f = a.s("filename");
    let profile = a.s("profile_filename");
    Ok(match n {
        "export_asset_pack" => return pack(a),
        "save_style_profile" => {
            ensure!(
                profile.to_lowercase().ends_with(".json"),
                "Profile must be .json"
            );
            let data = style(a["rules"].clone())?;
            let st = Stage::new(profile, a.b("overwrite"))?;
            fs::write(&st.tmp, serde_json::to_vec_pretty(&data)?)?;
            st.publish()?;
            return Ok(profile.into());
        }
        "validate_sprite_style" => validate(f, profile)?,
        "check_loop_continuity" | "check_foot_sliding" => motion(n, a)?,
        "generate_direction_variants" => variants(a)?,
        "mirror_animation" | "recolor_character" => {
            let dest = a.s("output_filename");
            let kind = if n == "mirror_animation" {
                ensure!(
                    matches!(a.s("axis"), "horizontal" | "vertical"),
                    "Invalid mirror axis"
                );
                a.s("axis")
            } else {
                "recolor"
            };
            transform(f, Path::new(dest), kind, a)?.publish()?;
            return Ok(dest.into());
        }
        _ => snapshot(n, a)?,
    }
    .to_string())
}
