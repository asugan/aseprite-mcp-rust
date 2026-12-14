use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
};

struct Client {
    child: Child,
    stdout: BufReader<std::process::ChildStdout>,
    id: u32,
}
impl Client {
    fn start(vars: &[(&str, &str)]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_aseprite-mcp-rust"));
        for (k, v) in vars {
            command.env(k, v);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut client = Self {
            child,
            stdout,
            id: 0,
        };
        let info=client.rpc("initialize",json!({"protocolVersion":"2025-06-18","clientInfo":{"name":"tests","version":"1"},"capabilities":{}}));
        assert_eq!(info["serverInfo"]["name"], "aseprite");
        client.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        client
    }
    fn send(&mut self, message: Value) {
        writeln!(self.child.stdin.as_mut().unwrap(), "{message}").unwrap();
    }
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        self.send(json!({"id":self.id,"jsonrpc":"2.0","method":method,"params":params}));
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        let msg: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(msg["id"], self.id);
        assert!(msg.get("error").is_none(), "{msg}");
        msg["result"].clone()
    }
    fn call(&mut self, name: &str, args: Value) -> Value {
        self.rpc("tools/call", json!({"name":name,"arguments":args}))
    }
    fn ok(&mut self, name: &str, args: Value) -> String {
        let res = self.call(name, args);
        assert_ne!(res["isError"], true, "{name}: {res}");
        res["content"][0]["text"].as_str().unwrap().to_owned()
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        self.child.stdin.take();
        self.child.wait().unwrap();
    }
}

#[test]
fn catalog_and_native_tools_without_aseprite() {
    let mut client = Client::start(&[("ASEPRITE_PATH", "/nonexistent/aseprite")]);
    let tools = client.rpc("tools/list", json!({}));
    let expected: Value = serde_json::from_str(include_str!("../src/tools.json")).unwrap();
    assert_eq!(tools["tools"], expected);
    assert_eq!(expected.as_array().unwrap().len(), 144);
    let batch: Vec<String> =
        serde_json::from_str(&client.ok("list_batch_operations", json!({}))).unwrap();
    assert_eq!(batch.len(), 39);
    assert!(!batch.iter().any(|n| n == "run_lua_script"));
    let ramp: Vec<String> =
        serde_json::from_str(&client.ok("generate_color_ramp", json!({"base_color":"#123456"})))
            .unwrap();
    assert_eq!(ramp[2], "#123456");
    for args in [
        json!({"width":1}),
        json!({"width":0,"height":2}),
        json!({"width":3,"height":4,"filename":"../bad.aseprite"}),
        json!({"width":1,"height":"4"}),
    ] {
        let r = client.call("create_canvas", args);
        assert_eq!(r["isError"], true);
        assert!(!r.to_string().contains("launch Aseprite"));
    }
}

#[test]
fn bitmap_override_metrics_and_native_palette() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let source = dir.join("font.png");
    let dest = dir.join("clean.png");
    let mut img = image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]));
    img.put_pixel(0, 0, image::Rgba([0, 0, 0, 100]));
    img.save(&source).unwrap();
    let font = json!({"sheets":[{"file":"font.png","chars":["A"],"cell_w":4,"cell_h":4,"ascent":4}],"overrides":{"65":{"rows":["##","##"],"ascent":2}}});
    fs::write(dir.join("font.json"), font.to_string()).unwrap();
    let mut client = Client::start(&[]);
    let metrics = client.ok(
        "measure_text",
        json!({"text":"A","font":dir,"size":2,"bold":1}),
    );
    assert!(
        metrics.contains("width=5 height=5 advance_width=7 above_baseline=4"),
        "{metrics}"
    );
    client.ok(
        "clean_pixel_art",
        json!({"filename":source,"output_filename":dest}),
    );
    assert_eq!(
        image::open(&dest).unwrap().to_rgba8().get_pixel(0, 0).0,
        [0; 4]
    );
    let colors = client.ok("extract_reference_palette", json!({"filename":dest}));
    assert_eq!(colors, "[\"#FF0000\"]");
}

#[cfg(unix)]
fn executable(dir: &std::path::Path, body: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join("test-aseprite");
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    path
}
#[cfg(unix)]
#[test]
fn timeout_and_stderr_do_not_break_stdio() {
    let tmp = tempfile::tempdir().unwrap();
    let exe = executable(tmp.path(), "exec sleep 30");
    let mut client = Client::start(&[
        ("ASEPRITE_PATH", exe.to_str().unwrap()),
        ("ASEPRITE_TIMEOUT_SECONDS", "0.15"),
    ]);
    let start = std::time::Instant::now();
    let result = client.call("run_lua_script", json!({"script":"print(1)"}));
    assert_eq!(result["isError"], true);
    assert!(result.to_string().contains("did not finish"));
    assert!(start.elapsed().as_secs() < 5);
    executable(tmp.path(), "echo 'broken' >&2; exit 2");
    let result = client.call("run_lua_script", json!({"script":"print(1)"}));
    assert!(result.to_string().contains("broken"));
    executable(tmp.path(), "if read line; then exit 3; fi; echo done");
    assert_eq!(
        client.ok("run_lua_script", json!({"script":"print(1)"})),
        "done\n"
    );
}

#[cfg(unix)]
#[test]
#[ignore = "requires Aseprite CLI"]
fn real_batch_one_launch_rollback_and_preview_cache() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let counter = dir.join("launches");
    let file = dir.join("test.aseprite");
    let exe = executable(
        dir,
        "echo x >> \"$COUNT_FILE\"; exec \"$REAL_ASEPRITE\" \"$@\"",
    );
    let real = std::env::var("ASEPRITE_PATH").unwrap_or_else(|_| "aseprite".into());
    let mut c = Client::start(&[
        ("COUNT_FILE", counter.to_str().unwrap()),
        ("REAL_ASEPRITE", &real),
        ("ASEPRITE_PATH", exe.to_str().unwrap()),
    ]);
    let count = || fs::read_to_string(&counter).unwrap().lines().count();
    c.ok(
        "create_canvas",
        json!({"filename":file,"width":16,"height":16}),
    );
    let layer = "ink \"@@save@@\"";
    c.ok("batch_operations", json!({"filename":file,"operations":[
        {"type":"add_layer","name":layer},
        {"type":"draw_rows","layer_name":layer,"frame_index":1,"x":2,"y":2,"rows":["R"],"legend":{"R":"#ff0000"}}
    ]}));
    assert_eq!(count(), 2);
    let before = fs::read(&file).unwrap();
    let bad = c.call(
        "batch_operations",
        json!({"filename":file,"operations":[
            {"type":"add_frame"}, {"type":"run_lua_script","script":"print(1)"}
        ]}),
    );
    assert_eq!(bad["isError"], true);
    assert_eq!(count(), 2);
    let bad = c.call(
        "batch_operations",
        json!({"filename":file,"operations":[
            {"type":"add_frame"}, {"type":"outline","layer_name":"missing","frame_index":1}
        ]}),
    );
    assert_eq!(bad["isError"], true);
    assert!(bad.to_string().contains("Step 2"));
    assert_eq!(count(), 3);
    assert_eq!(before, fs::read(&file).unwrap());
    let first = c.call("view_sprite", json!({"filename":file}));
    assert_eq!(first["content"][1]["mimeType"], "image/png");
    assert_eq!(first, c.call("view_sprite", json!({"filename":file})));
    assert_eq!(count(), 4);
    c.ok(
        "draw_pixels_at",
        json!({
            "filename": file, "layer_name": layer, "frame_index": 1,
            "pixels": [{"x":3,"y":3,"color":"#ff0000"}]
        }),
    );
    let next = c.call("view_sprite", json!({"filename":file}));
    assert_ne!(first["content"][1], next["content"][1]);
    assert_eq!(count(), 6);
    let json_report = |s: String| serde_json::from_str::<Value>(&s).unwrap();
    let info = json_report(c.ok("get_sprite_info", json!({"filename":file})));
    assert_eq!(info["layers"][1]["name"], layer);
    let audit = json_report(c.ok(
        "audit_animation",
        json!({"filename":file,"report_cels":true}),
    ));
    assert!(
        audit["cels"][0]["cels"]
            .as_array()
            .unwrap()
            .iter()
            .any(|cel| cel["layer"] == layer)
    );
    let check = json_report(c.ok(
        "animation_sanitize",
        json!({"filename":file,"report_only":true}),
    ));
    assert!(check["layer_stats"].get(layer).is_some());
    let scene = json_report(c.ok(
        "validate_scene",
        json!({"filename":file,"required_layers":["missing\"name"]}),
    ));
    assert_eq!(scene["missing_layers"][0], "missing\"name");
}
