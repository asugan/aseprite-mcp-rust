# Changelog

Notable changes to this project. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-14

First release.

### Added

- MCP server over stdio with 144 Aseprite tools: sprites, drawing, text, layers, frames, tags, palettes, native filters, slices, tilemaps, reference images, pixel analysis, exports and Lua scripting. See [docs/tools.md](docs/tools.md).
- `batch_operations`: up to 128 steps from 39 operations in one Aseprite launch, saved once and left untouched if any step fails.
- Staged, atomic writes. Tools that create files refuse to replace existing ones unless `overwrite` is `true`, and snapshots can be restored and the restore undone.
- Animation review: loop continuity, foot sliding, stray pixels, detached parts, palette drift, contact sheets, onion skins and shared style profiles.
- `--check`, `--version` and `--help`. Aseprite is found through `ASEPRITE_PATH`, `PATH` or common install locations on macOS, Windows and Linux.
- Prebuilt binaries for Linux (x86-64 and ARM64, static), macOS (Apple Silicon and Intel) and Windows (x86-64), with SHA-256 checksums.
- `install.sh` (macOS, Linux) and `install.ps1` (Windows): download the right archive, verify its checksum, install to `~/.local/bin` and run `--check`.
- Setup for Claude Code, Claude Desktop, Codex, Cursor, Devin Desktop, Gemini CLI, GitHub Copilot and Pi in [docs/clients.md](docs/clients.md), with approval settings for `run_lua_script` and the preview server tools.

### Known limitations

- Tested with a real Aseprite only on Linux. macOS and Windows builds pass the automated tests, which use a stand-in for Aseprite.
- Binaries are not code-signed, so macOS Gatekeeper and Windows SmartScreen warn on first run.
- The server works on saved files and cannot see unsaved changes in an open Aseprite window.
