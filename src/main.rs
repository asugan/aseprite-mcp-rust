use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt, model::*, service::RequestContext};
use serde_json::{Value as V, json};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, OnceLock, Weak},
};

mod analysis;
mod cli;
mod core;
mod drawing;
mod export;
mod imaging;
mod lua;
mod preview;
mod studio;
mod text;

struct Entry {
    tool: Tool,
    schema: V,
    validator: OnceLock<jsonschema::Validator>,
}
static CATALOG: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let tools: Vec<V> = serde_json::from_str(include_str!("tools.json")).unwrap();
    tools
        .into_iter()
        .map(|mut t| Entry {
            tool: serde_json::from_value(t.clone()).unwrap(),
            schema: t["inputSchema"].take(),
            validator: OnceLock::new(),
        })
        .collect()
});
fn entry(name: &str) -> Option<&'static Entry> {
    CATALOG.iter().find(|e| e.tool.name == name)
}
fn arguments(name: &str, mut args: V) -> Result<V> {
    let e = entry(name).context("Unknown tool")?;
    let obj = args.as_object_mut().context("Expected arguments object")?;
    let props = e.schema["properties"].as_object().unwrap();
    for (k, v) in obj.iter() {
        ensure!(props.contains_key(k), "Invalid argument {k}");
        let spec = &props[k];
        if v.is_number()
            && (spec["type"] == "integer"
                || spec.list("anyOf").iter().any(|t| t["type"] == "integer"))
        {
            ensure!(
                v.as_i64().is_some_and(|n| i32::try_from(n).is_ok()),
                "Invalid integer {k}"
            );
        }
    }
    for (k, p) in props {
        if !obj.contains_key(k)
            && let Some(d) = p.get("default")
        {
            obj.insert(k.clone(), d.clone());
        }
    }
    let validator = e
        .validator
        .get_or_init(|| jsonschema::validator_for(&e.schema).expect("bundled schema"));
    if let Err(err) = validator.validate(&args) {
        bail!("Invalid arguments: {err}")
    }
    Ok(args)
}
trait Args {
    fn s(&self, key: &str) -> &str;
    fn i(&self, key: &str) -> i64;
    fn f(&self, key: &str) -> f64;
    fn b(&self, key: &str) -> bool;
    fn list(&self, key: &str) -> &[V];
}
impl Args for V {
    fn s(&self, k: &str) -> &str {
        self[k].as_str().unwrap_or_default()
    }
    fn i(&self, k: &str) -> i64 {
        self[k].as_i64().unwrap_or_default()
    }
    fn f(&self, k: &str) -> f64 {
        self[k].as_f64().unwrap_or_default()
    }
    fn b(&self, k: &str) -> bool {
        self[k].as_bool().unwrap_or_default()
    }
    fn list(&self, k: &str) -> &[V] {
        self[k].as_array().map(Vec::as_slice).unwrap_or_default()
    }
}
#[derive(Default, Clone)]
struct Selection {
    layer: String,
    frame: i64,
}
#[derive(Default)]
struct Session {
    selections: Mutex<HashMap<PathBuf, Selection>>,
    locks: Mutex<HashMap<PathBuf, Weak<Mutex<()>>>>,
    previews: Mutex<HashMap<u16, preview::Preview>>,
}
impl Session {
    fn call(&self, name: &str, args: V) -> Result<CallToolResult> {
        let a = arguments(name, args)?;
        let file = a.s("filename");
        for field in entry(name).unwrap().schema.list("required") {
            let key = field.as_str().unwrap();
            if key.ends_with("filename")
                || matches!(key, "output_directory" | "directory" | "image_path")
            {
                ensure!(!a.s(key).is_empty(), "Invalid empty {key}");
            }
        }
        let mut paths = vec![];
        for k in [
            "filename",
            "output_filename",
            "source_filename",
            "target_filename",
            "data_filename",
            "profile_filename",
            "output_directory",
            "image_path",
            "reference",
        ] {
            let p = a.s(k);
            if !p.is_empty() {
                core::check_path(p)?;
                paths.push(core::key(p)?);
            }
        }
        for f in a.list("filenames") {
            let p = f.as_str().context("Invalid filename")?;
            core::check_path(p)?;
            paths.push(core::key(p)?);
        }
        // Lock in a stable order for multi-file edits. Unrelated sprites can run concurrently.
        paths.sort();
        paths.dedup();
        let locks: Vec<_> = {
            let mut map = self.locks.lock().unwrap();
            map.retain(|_, v| v.strong_count() > 0);
            paths
                .into_iter()
                .map(|p| {
                    let slot = map.entry(p).or_default();
                    slot.upgrade().unwrap_or_else(|| {
                        let lock = Arc::new(Mutex::new(()));
                        *slot = Arc::downgrade(&lock);
                        lock
                    })
                })
                .collect()
        };
        let _guards: Vec<_> = locks
            .iter()
            .map(|l| l.lock().unwrap_or_else(|e| e.into_inner()))
            .collect();
        if !file.is_empty()
            && !matches!(
                name,
                "create_canvas" | "restore_snapshot" | "list_snapshots"
            )
        {
            ensure!(Path::new(file).is_file(), "File {file} not found")
        }
        let result = match name {
            "view_sprite" | "animation_contact_sheet" => {
                let (text, png) = imaging::view(&a, name == "animation_contact_sheet")?;
                return Ok(CallToolResult::success(vec![
                    ContentBlock::text(text),
                    ContentBlock::image(BASE64_STANDARD.encode(png), "image/png"),
                ]));
            }
            "start_preview_server" | "stop_preview_server" => preview::run(self, name, &a)?,
            "measure_text" | "draw_text" | "list_text_fonts" => text::run(name, &a)?,
            "export_sprite" | "export_spritesheet" | "export_frame" | "export_tag"
            | "export_layers" | "export_animation" | "render_onion_skin" => export::run(name, &a)?,
            "resize_nearest_neighbor"
            | "remove_background"
            | "clean_pixel_art"
            | "match_reference_palette"
            | "pixelate_image"
            | "extract_reference_palette" => imaging::reference(name, &a)?,
            "create_snapshot"
            | "restore_snapshot"
            | "list_snapshots"
            | "compare_snapshots"
            | "check_loop_continuity"
            | "check_foot_sliding"
            | "save_style_profile"
            | "validate_sprite_style"
            | "export_asset_pack"
            | "mirror_animation"
            | "generate_direction_variants"
            | "recolor_character" => studio::run(name, &a)?,
            "run_lua_script" => {
                ensure!(!a.s("script").trim().is_empty(), "Script cannot be empty");
                let s = core::execute(file, a.s("script"), false)?;
                if s.trim().is_empty() {
                    "Script executed (no output printed)".into()
                } else {
                    s
                }
            }
            _ => lua::run(self, name, &a)?,
        };
        let mut selections = self.selections.lock().unwrap();
        match name {
            "create_canvas" | "restore_snapshot" => {
                selections.remove(&core::key(file)?);
            }
            "set_frame" => {
                selections.entry(core::key(file)?).or_default().frame = a.i("frame_index")
            }
            "set_layer" => {
                selections.entry(core::key(file)?).or_default().layer = a.s("layer_name").into()
            }
            _ if !a.s("output_filename").is_empty() => {
                selections.remove(&core::key(a.s("output_filename"))?);
            }
            _ => (),
        }
        let mut reply = CallToolResult::success(vec![ContentBlock::text(result.clone())]);
        if entry(name).unwrap().tool.output_schema.is_some() {
            reply.structured_content = Some(json!({"result":result}));
        }
        Ok(reply)
    }
}
#[derive(Default)]
struct Server(Arc<Session>);
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("aseprite", env!("CARGO_PKG_VERSION")))
            .with_instructions(include_str!("instructions.txt"))
    }
    fn get_tool(&self, name: &str) -> Option<Tool> {
        entry(name).map(|e| e.tool.clone())
    }
    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(
            CATALOG.iter().map(|e| e.tool.clone()).collect(),
        ))
    }
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let session = self.0.clone();
        let result = tokio::task::spawn_blocking(move || {
            session.call(
                &request.name,
                V::Object(request.arguments.unwrap_or_default()),
            )
        })
        .await
        .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(result
            .unwrap_or_else(|e| CallToolResult::error(vec![ContentBlock::text(format!("{e:#}"))]))
            .into())
    }
}
fn main() -> Result<std::process::ExitCode> {
    if let Some(code) = cli::run(std::env::args_os().skip(1)) {
        return Ok(code);
    }
    if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        eprintln!(
            "aseprite-mcp-rust {}: waiting for an MCP client on stdin. Run with --help for usage or --check to test the setup.",
            cli::VERSION
        );
    }
    serve()?;
    Ok(std::process::ExitCode::SUCCESS)
}
#[tokio::main(worker_threads = 2)]
async fn serve() -> Result<()> {
    Server::default()
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
