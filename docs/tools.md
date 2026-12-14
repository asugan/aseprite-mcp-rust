# Tools

All 144 tools, grouped by task. Each tool's full description and argument schema are sent to the MCP client at startup (`tools/list`); the source is [`src/tools.json`](../src/tools.json).

Conventions: absolute filenames, frame numbers start at 1, pixel coordinates start at 0, colors are hex strings such as `#EE7733`.

## Sprites and files

Create, copy, inspect and resize sprites.

| Tool | What it does |
| --- | --- |
| `create_canvas` | Create a new Aseprite canvas with specified dimensions. |
| `copy_sprite` | Copy a sprite to a new Aseprite file. |
| `get_sprite_info` | Return sprite info as JSON string (size, color mode, frame durations, layers, tags). |
| `resize_canvas` | Scale the canvas and all its content to new dimensions. |
| `crop_canvas` | Crop the canvas to the given rectangle, discarding content outside it. |
| `set_color_mode` | Convert the sprite's color mode. |
| `import_image_as_layer` | Import an image file (PNG, etc.) into a layer of the sprite. |
| `copy_layers_between_sprites` | Copy layers by name from a source sprite to a target sprite. |

## Drawing on the selected layer and frame

Quick drawing that uses the layer and frame chosen with `set_layer` and `set_frame` in this session.

| Tool | What it does |
| --- | --- |
| `set_layer` | Select a layer for basic drawing tools in this MCP session. |
| `set_frame` | Select a frame (1-based) for basic drawing tools in this MCP session. |
| `draw_pixels` | Draw pixels on the canvas with specified colors. |
| `draw_line` | Draw a line on the canvas. |
| `draw_rectangle` | Draw a rectangle on the canvas. |
| `draw_circle` | Draw a circle on the canvas. |
| `fill_area` | Fill an area with color using the paint bucket tool. |

## Drawing on an explicit layer and frame

Repeatable drawing: every call names its target. Prefer these for scripted work.

| Tool | What it does |
| --- | --- |
| `draw_rows` | Draw pixels from rows of characters, like ASCII art: one character per pixel. |
| `draw_pixels_at` | Draw pixels on a specific layer/frame. |
| `draw_line_at` | Draw a line on a specific layer/frame. |
| `draw_rectangle_at` | Draw a rectangle on a specific layer/frame. |
| `draw_circle_at` | Draw a circle on a specific layer/frame. |
| `draw_ellipse_at` | Draw an ellipse on a specific layer/frame. |
| `fill_area_at` | Fill an area on a specific layer/frame. |
| `draw_polygon` | Draw a polygon on a specific layer/frame. |
| `draw_path` | Draw a path using a polyline on a specific layer/frame. |
| `draw_iso_box` | Draw a solid box in 2:1 isometric projection, with clean 2-1 edges. |
| `apply_gradient_rect` | Apply a linear gradient fill to a rectangle. |
| `apply_dither_gradient` | Fill a rectangle with a two-color gradient using Bayer 4x4 ordered dithering. |
| `apply_dither_pattern` | Fill a rectangle with a uniform Bayer-dithered mix of two colors. |

## Text

Bitmap and TrueType text rendered as hard pixels.

| Tool | What it does |
| --- | --- |
| `list_text_fonts` | List fonts that draw_text can use. |
| `measure_text` | Measure text without drawing it. |
| `draw_text` | Draw text onto a sprite. |

## Layers

| Tool | What it does |
| --- | --- |
| `add_layer` | Add a new layer to the Aseprite file. |
| `add_group` | Add a new, empty group layer. |
| `delete_layer` | Delete a layer by name. |
| `rename_layer` | Rename a layer. |
| `duplicate_layer` | Duplicate a layer with all its cels across every frame. |
| `reorder_layer` | Move a layer to a new position in the layer stack. |
| `set_layer_visibility` | Set layer visibility by name. |
| `set_layer_opacity` | Set layer opacity by name (0-255). |
| `set_layer_blend_mode` | Set a layer's blend mode. |
| `merge_layer_down` | Merge a layer into the layer directly below it. |
| `flatten_sprite` | Flatten all layers into a single layer. |

## Frames and cels

| Tool | What it does |
| --- | --- |
| `add_frame` | Add a new frame to the Aseprite file. |
| `add_frames` | Add multiple frames to a sprite and optionally set their duration. |
| `delete_frame` | Delete a frame by index. |
| `set_frame_duration` | Set the duration of a frame in milliseconds. |
| `set_frame_duration_all` | Set the duration of all frames in milliseconds. |
| `duplicate_frame_range` | Duplicate a frame range and append copies to the end. |
| `copy_frame` | Copy all cels from a source frame to a target frame (or append). |
| `propagate_frame_to_range` | Copy all layers from a source frame to a range of frames. |
| `create_cel` | Create an empty cel on a layer/frame. |
| `clear_cel` | Delete a cel on a layer/frame. |
| `copy_cel` | Copy a cel from one frame to another. |
| `propagate_cels` | Copy cels from a source frame to a range of frames for specific layers. |
| `set_cel_position` | Set a cel's position in a specific layer and frame. |
| `set_cel_opacity` | Set the opacity of a single cel (0-255). |

## Tags and animation

| Tool | What it does |
| --- | --- |
| `set_tag` | Create or update an animation tag on the sprite. |
| `delete_tag` | Delete an animation tag by name. |
| `set_onion_skin` | Configure onion skin settings for Aseprite. |
| `tween_cel_positions` | Tween cel positions linearly across a frame range. |
| `tween_cel_positions_eased` | Tween cel positions with easing across a frame range. |
| `offset_cel_positions` | Offset cel positions by a delta across a frame range. |
| `oscillate_cel_positions` | Oscillate cel positions across a frame range using a sine wave. |
| `tween_cel_opacity_eased` | Tween cel opacity with easing across a frame range. |
| `tween_cel_scale_eased` | Tween cel scale with easing across a frame range. |
| `mirror_animation` | Mirror every layer and frame about the canvas center, keeping tags and timing, to a new .aseprite. |
| `generate_direction_variants` | Create named .aseprite variants by geometry, not inferred poses. Default: right-facing original + left. |
| `animation_workflow_guide` | Return a concise English guide for animating pixel art well. |

## Regions and transforms

| Tool | What it does |
| --- | --- |
| `move_region` | Cut a rectangular region of pixels and paste it at a new position. |
| `copy_region` | Copy a rectangular region of pixels to another position, layer, or frame. |
| `erase_region` | Erase (make transparent) a rectangular region of pixels. |
| `erase_color` | Make all pixels of a given color transparent (like a magic eraser). |
| `flip_layer` | Flip a layer's image horizontally or vertically. |
| `rotate_layer` | Rotate a layer's image 90, 180, or 270 degrees clockwise. |
| `outline_cel` | Add a 1px outline around all opaque pixels of a cel. |
| `replace_color` | Replace one color with another in a cel, preserving alpha. |

## Colors and palettes

| Tool | What it does |
| --- | --- |
| `get_palette` | Get the active sprite palette as a JSON array of hex colors. |
| `set_palette` | Set the active sprite palette using a list of hex colors. |
| `list_palette_presets` | List the built-in retro palette presets with their colors. |
| `apply_palette_preset` | Set the sprite palette to a built-in retro preset. |
| `generate_color_ramp` | Generate a shading ramp (dark to light) from a base color. |
| `quantize_to_palette` | Snap every pixel to the nearest color in the sprite's palette. |
| `extract_palette` | Build an OPTIMAL palette from the sprite via native ColorQuantization. |
| `remap_colors_in_cel_range` | Remap colors in a layer across a frame range using explicit mappings. |
| `recolor_character` | Create an RGB character variant. Replace #RRGGBB keys simultaneously, preserving alpha across frames. |
| `adjust_hsl` | Shift hue, saturation, and lightness of all opaque pixels in a cel. |

## Native Aseprite filters

Aseprite's own commands and filters.

| Tool | What it does |
| --- | --- |
| `outline_native` | Native Aseprite Outline around opaque pixels (app.command.Outline). |
| `adjust_hsl_native` | Native Hue/Saturation/Lightness filter (engine-quality vs adjust_hsl). |
| `adjust_brightness_contrast` | Native Brightness/Contrast filter (app.command.BrightnessContrast). |
| `invert_colors` | Native colour inversion (app.command.InvertColor). |
| `apply_convolution` | Native convolution filter (blur / sharpen / edge / emboss …). |
| `list_convolution_matrices` | List the built-in convolution-matrix names usable with apply_convolution. |

## Slices

Named regions with 9-patch centers and pivots for game engines.

| Tool | What it does |
| --- | --- |
| `create_slice` | Create a named slice (a rectangular region usable by game engines). |
| `set_slice_center` | Set a slice's 9-patch center rectangle (relative to the slice origin). |
| `set_slice_pivot` | Set a slice's pivot point (relative to the slice origin). |
| `list_slices` | List all slices with their bounds, 9-patch centers, and pivots. |
| `delete_slice` | Delete a slice by name. |

## Tilemaps

| Tool | What it does |
| --- | --- |
| `create_tilemap_layer` | Create a tilemap layer with its own tileset. |
| `draw_on_tile` | Draw pixels onto a tile in a tilemap layer's tileset. |
| `set_tiles` | Place tiles on a tilemap layer by grid position. |
| `get_tile_at` | Read which tile is placed at a grid position. |
| `get_tilemap_info` | Get tilemap layer info: tile size, tile count, and map dimensions. |

## Seeing and reading pixels

Images the agent can look at, and exact pixel data.

| Tool | What it does |
| --- | --- |
| `view_sprite` | Look at the sprite: returns an image of its frames that you can see directly. |
| `animation_contact_sheet` | Return a labeled PNG with timings. Sample evenly including both endpoints of long tags (2-16 samples). |
| `render_onion_skin` | Render a frame with neighboring frames as translucent onion-skin ghosts. |
| `read_rows` | Read a region as rows of characters plus a colour legend. |
| `get_pixel_color` | Read the RGBA color of a single pixel. |
| `get_pixels_rect` | Read all pixel colors in a rectangular region. |
| `get_composite_pixel` | Read the RGBA colour VISIBLE at a pixel (flattened composite of all layers). |
| `get_composite_rect` | Read VISIBLE RGBA over a rectangle (flattened composite of all layers). |
| `get_bounds` | Report where the drawn pixels are in each frame: their bounding box. |
| `get_color_stats` | Report the colors used in a frame and how often each appears. |
| `compare_frames` | Compare two frames and report how much they differ. |

## Quality checks

Catch mistakes that are easy to miss by eye.

| Tool | What it does |
| --- | --- |
| `lint_sprite` | Find mistakes that are easy to miss by eye, with exact coordinates. |
| `audit_animation` | Audit animation frames for overlaps and out-of-range layer activity. |
| `animation_sanitize` | Normalize animation consistency and optionally apply fixes. |
| `validate_scene` | Validate presence of layers and cels across a frame range. |
| `ensure_layers_present` | Ensure cels exist for layers across a frame range. |
| `check_loop_continuity` | Compare the playback seam to typical adjacent RGBA differences (including ping-pong order). |
| `check_foot_sliding` | Track one foot layer's ground-contact center across consecutive source frames (0-based ground_y). |
| `save_style_profile` | Save a shareable JSON art profile. Optional #RRGGBB palette, width/height, transparent padding, |
| `validate_sprite_style` | Check all visible frames against shared JSON rules; report bad frames, palette drift and transparent margins. |

## Reference images

Turn still images into clean pixel art, and match palettes.

| Tool | What it does |
| --- | --- |
| `pixelate_image` | Still reference to pixel art: optional edge color key, BOX downsample, hard alpha, palette reduction. |
| `match_reference_palette` | Map to a reference image OR explicit #RRGGBB palette, preserving alpha, without dithering. |
| `extract_reference_palette` | Extract up to 256 visible RGB colors by frequency from a still image. Returns a JSON hex list. |
| `remove_background` | Clear a #RRGGBB background (max channel difference 0-255). By default only clear edge-connected regions. |
| `clean_pixel_art` | Make alpha binary. Optionally remove single pixels with no opaque 8-neighbor (may remove stars). |
| `resize_nearest_neighbor` | Resize a still image without smoothing or palette changes. Output PNG or editable .aseprite. |

## Batches and snapshots

| Tool | What it does |
| --- | --- |
| `batch_operations` | Apply 1-128 edits to an existing sprite in order, with one launch and one atomic save. |
| `list_batch_operations` | List the tool names accepted as type in batch_operations. |
| `create_snapshot` | Save an exact persistent .aseprite checkpoint including layers, tags and palettes. Returns JSON with id. |
| `list_snapshots` | List this sprite path's checkpoints, newest first, even after the source was deleted. |
| `restore_snapshot` | Verify and restore a checkpoint. Automatically save the current file first and return its undo_id. |
| `compare_snapshots` | Compare whole-file identity, dimensions, frames and one composited frame. Empty other_id means current. |

## Export and preview

| Tool | What it does |
| --- | --- |
| `export_sprite` | Export the Aseprite file to another format. |
| `export_frame` | Export a single frame as a PNG, optionally scaled up. |
| `export_spritesheet` | Export frames as a sprite sheet, optionally with a JSON data file. |
| `export_layers` | Export each layer as its own PNG file named <layer>.png. |
| `export_tag` | Export the frames of an animation tag as a GIF or PNG sequence. |
| `export_animation` | Export the animation for sharing: a GIF (or PNG sequence), scaled, on a background. |
| `export_asset_pack` | Build a new engine-neutral directory with PNG sheets, native JSON and a manifest (durations/tags in JSON). |
| `start_preview_server` | Start a simple HTTP server to preview exported sprites. |
| `stop_preview_server` | Stop the preview HTTP server for a given port. |

## Scripting

| Tool | What it does |
| --- | --- |
| `run_lua_script` | Execute arbitrary Aseprite Lua code in batch mode (last resort). |
