# aseprite-mcp-rust

A local MCP stdio server for Aseprite. The server runs as a single Rust executable with embedded Lua templates. It needs no separate runtime or Lua interpreter. **Aseprite with Lua support is still required** for sprite edits, rendering and exports. The server works on saved files, not unsaved GUI state.

## Local development

```sh
aseprite --version
cargo build --release --locked
./target/release/aseprite-mcp-rust
```

The executable waits for an MCP client on stdin; stdout is reserved for JSON-RPC. Point a local stdio client at the absolute path to the executable. No installer, global configuration change or release is required to run the tests. Tested on Linux x86-64 with Rust 1.94.1 and Aseprite 1.x-dev.

| Environment | Default |
| --- | --- |
| `ASEPRITE_PATH` | `aseprite` on `PATH` |
| `ASEPRITE_TIMEOUT_SECONDS` | `60` per CLI invocation |
| `ASEPRITE_SNAPSHOT_DIR` | `~/.aseprite-mcp/snapshots` |

Use absolute filenames, one-based frame numbers and zero-based pixel coordinates. A session retains `set_frame` and `set_layer` for the basic drawing tools. Prefer explicit targets (`draw_rows`, `*_at`) for repeatable edits. Back up important files with `create_snapshot` before editing. Snapshots stay on disk until removed.

**Trust boundary:** `run_lua_script` executes caller-supplied code with Aseprite's permissions, outside the managed edit path. Require client approval for it. The optional preview server serves files from the supplied directory on loopback, for the life of the MCP session. Only serve a dedicated export directory. Neither tool is allowed inside a batch.

## Implementation

- `src/tools.json` is the 144-tool wire catalog: descriptions, schemas and defaults. `src/main.rs` registers it with `rmcp`, validates arguments and serializes operations on shared paths. The catalog is data, not a runtime proxy.
- `src/core.rs` runs Aseprite with a timeout and disconnected stdin. Managed sprite edits stage new files on the destination filesystem, check sprite headers and detect concurrent changes before publication. Publication is atomic **per file**, not a transaction across multiple outputs.
- `src/lua.rs`, `src/drawing.rs` and `lua/` implement drawing, layers, animation, palettes, selections, transforms, effects, tilemaps and quality checks. `build.rs` embeds the templates. `batch_operations` accepts 1–128 steps from [39 allowed operations](src/batch.json), validates them before launch, runs one Aseprite process and saves only once.
- `src/analysis.rs`, `src/imaging/`, `src/imaging.rs` and `src/text.rs` implement pixel analysis, reference conversion, preview sheets, bitmap fonts and TrueType rasterization. A revision-keyed cache holds up to 32 MiB of decoded frame data.
- `src/studio.rs`, `src/export.rs` and `src/preview.rs` handle snapshots, variants, loop and foot-motion checks, style profiles, parallel asset packs, exports and local preview.

Example `batch_operations` arguments after `create_canvas`:

```json
{
  "filename": "/tmp/demo.aseprite",
  "operations": [
    {"type": "add_layer", "layer_name": "body"},
    {"type": "draw_rows", "layer_name": "body", "frame_index": 1, "x": 2, "y": 2,
     "rows": [".A.", "ABA", ".A."], "legend": {"A": "#EE7733", "B": "#008080"}},
    {"type": "add_frame"},
    {"type": "set_tag", "name": "idle", "from_frame": 1, "to_frame": 2}
  ]
}
```

## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
# Include the real CLI test on Unix:
cargo test --locked -- --include-ignored
```

Rust tests cover timeouts, no-clobber writes, batch rollback, CLI launch counts and cache invalidation. Local performance depends on the installed Aseprite and system load; repeated previews can reuse cached renders, but ordinary edits still launch Aseprite.

## License

MIT. See [LICENSE](LICENSE). Aseprite itself is not bundled.
