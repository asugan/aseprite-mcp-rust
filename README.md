# Aseprite MCP

[![CI](https://github.com/asugan/aseprite-mcp-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/asugan/aseprite-mcp-rust/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-orange.svg)
![MCP over stdio](https://img.shields.io/badge/MCP-stdio-6e56cf.svg)

**Let your AI agent draw, animate and export pixel art with [Aseprite](https://www.aseprite.org/).**

<p align="center">
  <img src="examples/koz/Koz-Moonrise.gif" width="576" alt="Pixel-art fox in a turquoise scarf leaping for a firefly by a moonlit lake, animated">
  <br>
  <sub><i>Köz leaps for a firefly: a 144×108 scene with 8 layers and 16 frames, drawn and animated by an AI agent through this server. <a href="#example-köz">More below</a>.</i></sub>
</p>

Aseprite MCP is a [Model Context Protocol](https://modelcontextprotocol.io/) server that gives AI agents (Claude Code, Cursor, Pi and any other MCP client) 144 tools for Aseprite. The agent can create sprites, draw with exact pixel coordinates, build layers, frames and tags, shade with real palettes, look at what it drew, check its animation for mistakes and export sprite sheets and GIFs for your game.

- **One small executable.** Starts in about 8 ms and uses about 10 MiB of memory. The Lua scripts are built in, so there is no Python, Node.js or other runtime to install. Aseprite does the actual editing.
- **The agent sees its work.** `view_sprite` returns an image the model can look at, `read_rows` returns pixels as text, and contact sheets and onion skins show motion.
- **Fast batches.** `batch_operations` applies up to 128 edits with one Aseprite launch and one save: 20 edits take about 19 ms instead of about 350 ms as separate calls. If any step fails, the file is left untouched.
- **Reviews animation like an artist would.** Loop seams, foot sliding, stray pixels, detached parts, palette drift and shared style rules, reported with coordinates.
- **Careful with your files.** Writes are staged and published atomically, files that change mid-operation are never overwritten, and snapshots let you roll back.
- **Game-ready output.** Sprite sheets with JSON, GIFs, per-tag exports, layer PNGs, slices with 9-patch centers and pivots, and engine-neutral asset packs.

## Example: Köz

Köz ("ember" in Turkish) is a fox in a turquoise scarf, leaping for a firefly under a rising moon. An AI agent drew and animated the whole piece with this server's tools.

<p align="center">
  <img src="examples/koz/Koz.png" width="400" alt="Köz sitting in the grass, looking at a firefly">
  <img src="examples/koz/Leap.png" width="400" alt="Köz in mid-air, catching the firefly">
</p>

- **Scene:** 144×108 pixels on 8 layers: `Twilight`, `Bank`, `Shadow`, `Plume`, `Paws`, `Scarf`, `Face` and `Fireflies`.
- **Animation:** 16 frames in a 1.6-second loop. Köz stretches in the air and squashes on landing; the tail, scarf, eyes, fireflies and stars move too. `check_loop_continuity` found no jump at the seam.
- **Game sprite:** the four character layers were copied into their own 80×80 sprite with `copy_layers_between_sprites`, then exported as a transparent sprite sheet with JSON.

The agent reviews its frames with `animation_contact_sheet`:

<p align="center">
  <img src="examples/koz/Motion.png" width="820" alt="Contact sheet with eight labeled frames of the leap and their durations">
</p>

And the game gets a transparent sheet and its JSON data:

<p align="center">
  <img src="examples/koz/Koz-Sheet.png" alt="Sprite sheet with 16 frames of Köz on a transparent background">
  <br>
  <img src="examples/koz/Koz-Sprite.gif" width="200" alt="Köz alone, animated on a transparent background">
</p>

| File | Contents |
| --- | --- |
| [`Koz-Moonrise.aseprite`](examples/koz/Koz-Moonrise.aseprite) | The full scene, with layers, timing and the `Firefly` tag |
| [`Koz.aseprite`](examples/koz/Koz.aseprite) | The character alone, 80×80 |
| [`Koz-Sheet.png`](examples/koz/Koz-Sheet.png), [`Koz-Sheet.json`](examples/koz/Koz-Sheet.json) | Sprite sheet and frame data for a game engine |
| [`Koz-Moonrise.gif`](examples/koz/Koz-Moonrise.gif), [`Koz-Sprite.gif`](examples/koz/Koz-Sprite.gif) | Animated previews, scaled 5× |

Open the `.aseprite` files in Aseprite to look at every layer and frame.

## Quick start

**1. Install [Aseprite](https://www.aseprite.org/).** It is a paid app (also on Steam) and can be compiled from its source code. It is not included here.

**2. Install the server.** On macOS and Linux:

```sh
curl -fsSL https://github.com/asugan/aseprite-mcp-rust/releases/latest/download/install.sh | sh
```

On Windows, in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/asugan/aseprite-mcp-rust/releases/latest/download/install.ps1 | iex"
```

The script downloads the executable for your system, verifies its SHA-256 checksum and installs it to `~/.local/bin` (`%USERPROFILE%\.local\bin` on Windows). [Installation](#installation) covers options, manual downloads and building from source.

The installer then runs `aseprite-mcp-rust --check`, which finds Aseprite, runs a Lua test script and checks that snapshots can be saved:

```text
ok    Aseprite: /home/you/.local/bin/aseprite (PATH)
ok    Version: Aseprite 1.x-dev
ok    Lua scripting: API 40
ok    Snapshots: /home/you/.aseprite-mcp/snapshots
```

**3. Add it to your MCP client** with the full path the installer printed. Claude Code:

```sh
claude mcp add --scope user aseprite -- ~/.local/bin/aseprite-mcp-rust
```

Clients configured with JSON (Claude Desktop, Cursor, Devin Desktop and others):

```json
{
  "mcpServers": {
    "aseprite": {
      "command": "/home/you/.local/bin/aseprite-mcp-rust",
      "env": { "ASEPRITE_PATH": "/path/to/aseprite" }
    }
  }
}
```

Most JSON files need the full path: `~` is not expanded. `ASEPRITE_PATH` is only needed when `--check` cannot find Aseprite by itself. On Windows, escape backslashes in JSON: `C:\\Users\\you\\.local\\bin\\aseprite-mcp-rust.exe`.

**[docs/clients.md](docs/clients.md)** has the setup for Claude Code, Claude Desktop, Codex, Cursor, Devin Desktop (formerly Windsurf), Gemini CLI, GitHub Copilot in VS Code and Pi, including how to make each one ask before `run_lua_script` and the preview server tools run.

**4. Ask.** For example:

> Draw a 32×32 knight with a 6-frame idle loop. Check the loop and show me a contact sheet.

> Make a 16×16 spinning coin and export a sprite sheet with JSON to `assets/coin/`.

> Look at `player.aseprite`. Do the feet slide in the run cycle? Fix it.

> Turn `reference.png` into 64×64 pixel art with the PICO-8 palette.

> Make a fire-colored variant of the slime and export both as GIFs.

## Requirements

- **Aseprite** with Lua scripting, which official builds include. Version 1.3 or newer is recommended; the tilemap tools need it.
- Prebuilt executables for Linux (x86-64, ARM64), macOS (Apple Silicon, Intel) and Windows (x86-64). Building from source needs Rust 1.89 or newer.

Developed and tested on Linux x86-64 with an Aseprite development build compiled from source. CI builds and tests on Linux, macOS and Windows, but without Aseprite, so real use on macOS and Windows is not tested yet.

## Installation

### Install script

The commands in [Quick start](#quick-start) install the latest release. Run them again to update. Options:

| `install.sh` | `install.ps1` | Environment variable | Default |
| --- | --- | --- | --- |
| `--version v0.1.0` | `-Version v0.1.0` | `ASEPRITE_MCP_VERSION` | latest release |
| `--install-dir DIR` | `-InstallDir DIR` | `ASEPRITE_MCP_INSTALL_DIR` | `~/.local/bin` |
| | `-NoModifyPath` | `ASEPRITE_MCP_NO_MODIFY_PATH=1` | add to user `PATH` |

Pass flags through the pipe with `sh -s --`, for example `curl -fsSL .../install.sh | sh -s -- --version v0.1.0`. With `irm | iex`, use the environment variables.

`install.sh` never uses `sudo` or edits shell profiles; if the folder is not on your `PATH`, it prints the line to add. `install.ps1` adds the folder to your user `PATH`. MCP clients need the full path either way.

### Manual download

Download the archive for your system from [Releases](https://github.com/asugan/aseprite-mcp-rust/releases) and put the executable anywhere:

| System | Archive |
| --- | --- |
| Linux x86-64 (static, any distribution) | `aseprite-mcp-rust-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM64 (static, any distribution) | `aseprite-mcp-rust-aarch64-unknown-linux-musl.tar.gz` |
| macOS Apple Silicon | `aseprite-mcp-rust-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `aseprite-mcp-rust-x86_64-apple-darwin.tar.gz` |
| Windows x86-64 | `aseprite-mcp-rust-x86_64-pc-windows-msvc.zip` |

Check the download against `SHA256SUMS` from the same release:

```sh
grep aseprite-mcp-rust-aarch64-apple-darwin.tar.gz SHA256SUMS | shasum -a 256 -c
```

On Windows, compare the `SHA256SUMS` line with `Get-FileHash aseprite-mcp-rust-x86_64-pc-windows-msvc.zip`.

The executables are not code-signed. macOS blocks files downloaded with a browser until you run `xattr -d com.apple.quarantine aseprite-mcp-rust`; Windows may ask you to unblock the `.exe` in its file properties. The install scripts download with `curl` and PowerShell, which do not mark files this way.

### From source

```sh
cargo install --git https://github.com/asugan/aseprite-mcp-rust --locked
```

This installs the latest `main` to `~/.cargo/bin`; add `--tag v0.1.0` for a release. To work on the code, clone the repository and run `cargo build --release --locked`; the executable is `target/release/aseprite-mcp-rust`.

### Uninstall

Delete the executable. On Windows, also remove its folder from your user `PATH` (Settings → System → About → Advanced system settings → Environment Variables). Snapshots and fonts live in `~/.aseprite-mcp`.

## Configuration

| Environment variable | Default | Purpose |
| --- | --- | --- |
| `ASEPRITE_PATH` | `PATH`, then common install locations | Aseprite executable |
| `ASEPRITE_TIMEOUT_SECONDS` | `60` | Stop an Aseprite run that takes longer |
| `ASEPRITE_SNAPSHOT_DIR` | `~/.aseprite-mcp/snapshots` | Where snapshots are kept |

| Flag | Purpose |
| --- | --- |
| `--check` | Check Aseprite, Lua scripting and the snapshot folder. Exits with 1 if something is wrong. |
| `--version`, `--help` | Print the version or usage |

Without flags, the server talks JSON-RPC on stdin/stdout and exits when the client disconnects.

MCP clients often start servers with a reduced `PATH`. When Aseprite is not on it, the server looks in these places:

- **macOS:** `/Applications`, `~/Applications` and the Steam library, under `Aseprite.app/Contents/MacOS/aseprite`
- **Windows:** `Aseprite\Aseprite.exe` and `Steam\steamapps\common\Aseprite\Aseprite.exe` under Program Files
- **Linux:** `~/.local/bin`, the Steam library in `~/.steam/steam` or `~/.local/share/Steam`, `/usr/local/bin` and `/usr/bin`

`draw_text` uses bitmap fonts and `.ttf`/`.otf` files from `~/.aseprite-mcp/fonts`, plus the system font folders.

## Tools

The full list with a description for each tool is in [docs/tools.md](docs/tools.md). The client also receives every description and argument schema when it connects.

| Group | Tools |
| --- | --- |
| Sprites and files | `create_canvas`, `copy_sprite`, `get_sprite_info`, `resize_canvas`, `crop_canvas`, `set_color_mode`, `import_image_as_layer`, `copy_layers_between_sprites` |
| Drawing on the selected layer and frame | `set_layer`, `set_frame`, `draw_pixels`, `draw_line`, `draw_rectangle`, `draw_circle`, `fill_area` |
| Drawing on an explicit layer and frame | `draw_rows`, `draw_pixels_at`, `draw_line_at`, `draw_rectangle_at`, `draw_circle_at`, `draw_ellipse_at`, `fill_area_at`, `draw_polygon`, `draw_path`, `draw_iso_box`, `apply_gradient_rect`, `apply_dither_gradient`, `apply_dither_pattern` |
| Text | `list_text_fonts`, `measure_text`, `draw_text` |
| Layers | `add_layer`, `add_group`, `delete_layer`, `rename_layer`, `duplicate_layer`, `reorder_layer`, `set_layer_visibility`, `set_layer_opacity`, `set_layer_blend_mode`, `merge_layer_down`, `flatten_sprite` |
| Frames and cels | `add_frame`, `add_frames`, `delete_frame`, `set_frame_duration`, `set_frame_duration_all`, `duplicate_frame_range`, `copy_frame`, `propagate_frame_to_range`, `create_cel`, `clear_cel`, `copy_cel`, `propagate_cels`, `set_cel_position`, `set_cel_opacity` |
| Tags and animation | `set_tag`, `delete_tag`, `set_onion_skin`, `tween_cel_positions`, `tween_cel_positions_eased`, `offset_cel_positions`, `oscillate_cel_positions`, `tween_cel_opacity_eased`, `tween_cel_scale_eased`, `mirror_animation`, `generate_direction_variants`, `animation_workflow_guide` |
| Regions and transforms | `move_region`, `copy_region`, `erase_region`, `erase_color`, `flip_layer`, `rotate_layer`, `outline_cel`, `replace_color` |
| Colors and palettes | `get_palette`, `set_palette`, `list_palette_presets`, `apply_palette_preset`, `generate_color_ramp`, `quantize_to_palette`, `extract_palette`, `remap_colors_in_cel_range`, `recolor_character`, `adjust_hsl` |
| Native Aseprite filters | `outline_native`, `adjust_hsl_native`, `adjust_brightness_contrast`, `invert_colors`, `apply_convolution`, `list_convolution_matrices` |
| Slices | `create_slice`, `set_slice_center`, `set_slice_pivot`, `list_slices`, `delete_slice` |
| Tilemaps | `create_tilemap_layer`, `draw_on_tile`, `set_tiles`, `get_tile_at`, `get_tilemap_info` |
| Seeing and reading pixels | `view_sprite`, `animation_contact_sheet`, `render_onion_skin`, `read_rows`, `get_pixel_color`, `get_pixels_rect`, `get_composite_pixel`, `get_composite_rect`, `get_bounds`, `get_color_stats`, `compare_frames` |
| Quality checks | `lint_sprite`, `audit_animation`, `animation_sanitize`, `validate_scene`, `ensure_layers_present`, `check_loop_continuity`, `check_foot_sliding`, `save_style_profile`, `validate_sprite_style` |
| Reference images | `pixelate_image`, `match_reference_palette`, `extract_reference_palette`, `remove_background`, `clean_pixel_art`, `resize_nearest_neighbor` |
| Batches and snapshots | `batch_operations`, `list_batch_operations`, `create_snapshot`, `list_snapshots`, `restore_snapshot`, `compare_snapshots` |
| Export and preview | `export_sprite`, `export_frame`, `export_spritesheet`, `export_layers`, `export_tag`, `export_animation`, `export_asset_pack`, `start_preview_server`, `stop_preview_server` |
| Scripting | `run_lua_script` |

**Guides:** the server sends drawing and animation guidance to the client when it connects, and `animation_workflow_guide` returns focused advice for characters (walks, jumps, attacks), idle loops and environments.

## Working with sprites

- **Coordinates:** use absolute filenames. Frame numbers start at 1 and pixel coordinates at 0.
- **Saved files only:** the server reads and writes `.aseprite` files on disk. It cannot see unsaved changes in an open Aseprite window, so save before asking the agent and reopen the file afterwards.
- **A good loop:** `create_snapshot` → `batch_operations` → `view_sprite` → fix → `check_loop_continuity` and `animation_contact_sheet` → export.

A batch runs up to 128 steps from [39 operations](src/batch.json) in a single Aseprite launch. The whole batch is validated before Aseprite starts and the file is saved once at the end; if any step fails, the file stays as it was.

```json
{
  "filename": "/home/you/art/slime.aseprite",
  "operations": [
    {"type": "add_layer", "layer_name": "body"},
    {"type": "draw_rows", "layer_name": "body", "frame_index": 1, "x": 2, "y": 2,
     "rows": [".A.", "ABA", ".A."], "legend": {"A": "#EE7733", "B": "#008080"}},
    {"type": "add_frame"},
    {"type": "set_tag", "name": "idle", "from_frame": 1, "to_frame": 2}
  ]
}
```

`draw_rows` draws pixels from rows of characters, like ASCII art, and `read_rows` reads them back the same way. Together they let the agent edit details pixel by pixel and check the result as text.

Snapshots are exact copies of the `.aseprite` file, including layers, tags and palettes. `restore_snapshot` saves the current file first and returns its ID, so a restore can be undone. Snapshots stay on disk until you delete them.

## Security

- `run_lua_script` runs any Lua code with Aseprite's permissions, including file access. **[Configure your client](docs/clients.md) to ask before it runs.** It is not allowed inside a batch.
- `start_preview_server` serves a folder over HTTP on `127.0.0.1` until the session ends. Only serve a folder of exports.
- Filenames containing `..` are rejected. Every output is written to a temporary file next to its destination and then moved into place, one file at a time. Symlinks are never replaced, and a file that changed during an operation is not overwritten.
- Tools that create new files (`create_canvas`, reference conversions, variants and others) refuse to replace an existing file unless `overwrite` is `true`. Exports replace their output files.
- Aseprite runs with stdin closed and a time limit, 60 seconds by default.

## Performance

Measured on Linux x86-64 with Aseprite built from source, using `tests/benchmark.py` (median of 5 runs):

| Measurement | Result |
| --- | ---: |
| Startup and tool listing | 7.5 ms |
| Memory after start | 9.5 MiB |
| 20 edits as separate calls | 345 ms |
| 20 edits in one batch | 19 ms |
| Repeated preview of an unchanged sprite | 2.0 ms |

Each edit launches Aseprite, which takes about 17 ms per call on this machine; a batch pays that cost once. Previews of unchanged sprites come from a 32 MiB cache.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The tests start the compiled server and talk to it over stdio like a real client. They cover the tool catalog, argument validation, finding and launching Aseprite, timeouts, `--check`, atomic writes and native image tools. A stand-in script plays Aseprite where a real one is not needed.

One ignored test drives the real Aseprite: batch rollback, launch counts, the preview cache and names with quotes and Lua-like text. Run it with Aseprite installed:

```sh
cargo test --locked -- --include-ignored
```

[CI](.github/workflows/ci.yml) runs format, Clippy and tests on Linux, macOS and Windows for every push and pull request, plus a build check on Rust 1.89. Hosted runners have no Aseprite, so CI skips the ignored test.

Measure performance with `cargo build --release --locked && python3 tests/benchmark.py`.

### Releases

The [release workflow](.github/workflows/release.yml) builds the [archives](#manual-download) with `cargo build --profile dist --locked`, which makes a smaller, stripped binary but compiles slower than `--release`. Each archive holds the executable, this README, `LICENSE` and `CHANGELOG.md`. The release also carries `install.sh`, `install.ps1` and `SHA256SUMS`. CI runs both install scripts against a local copy of a release on every push. Before packaging, the workflow runs each binary with `--version` and checks that the Linux and Windows binaries need no extra system libraries. The Intel macOS binary is run only if the macOS runner has Rosetta 2.

To publish a release:

1. Set `version` in `Cargo.toml`, run `cargo check` to update `Cargo.lock`, and date the version's heading in [CHANGELOG.md](CHANGELOG.md): `## [0.2.0] - 2027-01-31`.
2. Commit, push to `main` and wait for CI.
3. Optionally, run the Release workflow by hand from the Actions tab. It builds every archive without publishing and uploads them as the `release-preview` artifact.
4. Tag and push: `git tag v0.2.0 && git push origin v0.2.0`. The workflow checks that the tag matches `Cargo.toml` and the changelog, builds all archives and publishes the release with the changelog section as its notes. Relative links in that section are rewritten to point at the tagged files.

### Code map

| File | Responsibility |
| --- | --- |
| `src/main.rs` | MCP server, tool dispatch, argument validation and per-file locking |
| `src/cli.rs` | `--check`, `--version` and `--help` |
| `src/tools.json`, `src/batch.json`, `src/instructions.txt` | Tool catalog (descriptions, schemas and defaults), batch operations and the guidance sent to clients |
| `src/core.rs` | Finding and running Aseprite, timeouts and staged atomic writes |
| `src/lua.rs`, `src/drawing.rs`, `lua/` | Lua templates for drawing, layers, animation, palettes, transforms, effects and tilemaps, embedded by `build.rs` |
| `src/analysis.rs`, `src/imaging.rs`, `src/imaging/` | Pixel analysis, previews, the frame cache and reference image conversion |
| `src/text.rs` | Bitmap fonts and TrueType text |
| `src/studio.rs` | Snapshots, variants, loop and foot-sliding checks, style profiles and asset packs |
| `src/export.rs`, `src/preview.rs` | Exports and the local preview server |

## Contributing

Issues and pull requests are welcome. Please run the checks above. If you change Lua templates or anything that runs Aseprite, also run the ignored test with Aseprite installed. New tools need an entry in `src/tools.json` and a line in `docs/tools.md`; a test checks that every tool is documented.

## License

[MIT](LICENSE). Aseprite is developed by Igara Studio; this project is not affiliated with it and does not include Aseprite.
