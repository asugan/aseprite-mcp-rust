use super::*;
use crate::core::{Stage, command, path};
use std::fs;

pub fn suffix(s: &str, ext: &str) -> String {
    if s.to_lowercase().ends_with(&format!(".{ext}")) {
        s.into()
    } else {
        format!("{s}.{ext}")
    }
}
pub fn run(n: &str, a: &V) -> Result<String> {
    let f = a.s("filename");
    let input = std::path::absolute(f)?;
    let mut source = path(&input)?;
    let mut dest = a.s("output_filename").to_owned();
    let meta = a.s("data_filename");
    let mut tag = a.s("tag_name");
    let dir = tempfile::tempdir()?;
    let copy = dir.path().join("export.aseprite");
    let data = dir.path().join("meta.json");
    let images = dir.path().join("images");
    fs::create_dir(&images)?;
    let scale = a.get("scale").map_or(1, |_| a.i("scale"));
    ensure!((1..=64).contains(&scale), "scale must be between 1 and 64");
    let scale = scale.to_string();
    let padding = a.i("padding").to_string();
    let range;
    let mut args = vec!["--batch"];
    match n {
        "render_onion_skin" => {
            ensure!(
                a.i("before") >= 0
                    && a.i("after") >= 0
                    && (0..=255).contains(&a.i("ghost_opacity")),
                "Invalid onion skin options"
            );
            dest = suffix(&dest, "png");
            let stage = Stage::new(&dest, true)?;
            let vars = lua::Vars::from([("output_filename", lua::esc(path(&stage.tmp)?))]);
            core::execute(f, &lua::render(n, a, &vars)?, true)?;
            stage.publish()?;
            return Ok(format!("Onion-skin render saved to {dest}"));
        }
        "export_sprite" => {
            let ext = a.s("format").to_lowercase();
            ensure!(
                ext.bytes().all(|c| c.is_ascii_alphanumeric()) && !ext.is_empty(),
                "Invalid format"
            );
            dest = suffix(&dest, &ext);
            args.push(source);
        }
        "export_layers" => {
            if a.b("include_hidden") {
                args.push("--all-layers");
            }
            args.extend(["--split-layers", source]);
            dest = path(&Path::new(a.s("output_directory")).join("{layer}.png"))?.into();
        }
        "export_frame" => {
            let i = a.i("frame_index");
            ensure!(
                i > 0 && (!core::is_sprite(&input) || i <= core::header(&input)?[2]),
                "Invalid frame index"
            );
            range = format!("{},{}", i - 1, i - 1);
            args.extend([source, "--frame-range", &range]);
            dest = suffix(&dest, "png");
        }
        "export_spritesheet" => {
            ensure!(
                matches!(
                    a.s("sheet_type"),
                    "horizontal" | "vertical" | "rows" | "columns" | "packed"
                ),
                "Invalid sheet_type"
            );
            ensure!(a.i("padding") >= 0, "padding must be >= 0");
            ensure!(
                matches!(a.s("data_format"), "json-array" | "json-hash"),
                "Invalid data_format"
            );
            dest = suffix(&dest, "png");
            if !tag.is_empty() {
                let out = lua::simple(n, a)?;
                range = out
                    .lines()
                    .find_map(|l| l.strip_prefix("RANGE:"))
                    .context("Failed to resolve tag")?
                    .to_owned();
                args.extend(["--frame-range", &range]);
            }
            args.push(source);
        }
        "export_tag" | "export_animation" => {
            if n == "export_tag" {
                lua::simple(n, a)?;
            } else {
                tag = a.s("tag");
                let bg = a.s("background");
                ensure!(
                    dest.to_lowercase().ends_with(".gif") || dest.to_lowercase().ends_with(".png"),
                    "output_filename must end in .gif or .png"
                );
                if !bg.is_empty() || !tag.is_empty() {
                    let [r, g, b, alpha] = if bg.is_empty() {
                        [0; 4]
                    } else {
                        drawing::color(bg)?
                    };
                    let opts = json!({"tag":tag,"bg":!bg.is_empty(),"r":r,"g":g,"b":b,"a":alpha,"safe_copy":path(&copy)?,"filename":f});
                    lua::simple(n, &opts)?;
                    if !bg.is_empty() {
                        source = path(&copy)?;
                    }
                }
            }
            args.push(source);
            if !tag.is_empty() {
                args.extend(["--tag", tag]);
            }
        }
        _ => bail!("Unknown export"),
    }
    if scale != "1" {
        args.extend(["--scale", &scale]);
    }
    let target = std::path::absolute(&dest)?;
    let output = images.join(target.file_name().context("Invalid output")?);
    if n == "export_spritesheet" {
        args.extend(["--sheet-type", a.s("sheet_type")]);
        if padding != "0" {
            args.extend(["--shape-padding", &padding]);
        }
        if !meta.is_empty() {
            args.extend(["--data", path(&data)?, "--format", a.s("data_format")]);
            if a.b("list_tags") {
                args.push("--list-tags");
            }
        }
        args.push("--sheet");
    } else {
        args.push("--save-as");
    }
    args.push(path(&output)?);
    command(&args)?;
    let single = matches!(n, "export_frame" | "export_spritesheet");
    let mut pairs = vec![];
    for item in fs::read_dir(images)? {
        let item = item?;
        if item.file_type()?.is_file() {
            pairs.push((
                item.path(),
                if single {
                    target.clone()
                } else {
                    target.with_file_name(item.file_name())
                },
            ));
        }
    }
    ensure!(
        !pairs.is_empty() && (!single || pairs.len() == 1),
        "Failed to export: unexpected output count {}",
        pairs.len()
    );
    if !meta.is_empty() {
        pairs.push((data, PathBuf::from(meta)));
    }
    let mut seen = vec![core::key(f)?];
    let mut staged = vec![];
    for (src, dst) in pairs {
        let key = core::key(path(&dst)?)?;
        ensure!(!seen.contains(&key), "Conflicting output");
        seen.push(key);
        let stage = Stage::new(&dst, true)?;
        ensure!(fs::copy(src, &stage.tmp)? > 0, "Failed: empty output");
        staged.push(stage);
    }
    let files = staged
        .iter()
        .map(|s| s.dest.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    for stage in staged {
        stage.publish()?;
    }
    let what = if n == "export_spritesheet" {
        "Sprite sheet".into()
    } else if !tag.is_empty() {
        format!("Tag '{tag}'")
    } else {
        "Sprite".into()
    };
    Ok(format!("{what} exported to {files}"))
}
