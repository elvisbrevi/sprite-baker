<h1 align="center">Sprite Baker</h1>

<p align="center">
  <strong>Turn 3D animations into 2D sprite sheets.</strong><br>
  Choose a camera angle and a frame count. Sprite Baker picks the key poses and preserves the timing of the clip.
</p>

<p align="center">
  <a href="assets/courier.png"><img src="docs/demos/courier-Run.gif" width="26%" alt="Courier running in eight frames. Open the PNG sprite sheet."></a>
  <a href="docs/demos/rover-Jump.png"><img src="docs/demos/rover-Jump.gif" width="29%" alt="Rover jumping in eight frames. Open the PNG sprite sheet."></a>
  <a href="assets/fox.png"><img src="docs/demos/fox-Run.gif" width="29%" alt="Fox running in eight frames. Open the PNG sprite sheet."></a>
  <br>
  <sub>Eight frames each. Click any GIF to open its PNG sprite sheet.</sub>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#cli-and-ai-agents">CLI and AI agents</a> ·
  <a href="#sample-models">Models</a> ·
  <a href="#output-formats">Formats</a>
</p>

## The editor in action

Play Courier’s run, switch to **Sheet** to review all eight poses, then click **Background** to check transparency before exporting. The checkerboard appears only in the preview.

[![Sprite Baker plays Courier’s run, displays a four-column sheet, exports a PNG, and plays Fox’s run.](docs/demos/editor.gif)](docs/editor.png)

[Full-size screenshot](docs/editor.png) · [Exported PNG](assets/courier.png) · [Animated GIF](docs/demos/courier-Run.gif)

## Quick start

The desktop editor uses **Rust and GPUI**. You can preview and export the three bundled animations without installing Blender. To import a model or change the capture settings, install **Blender** and check that `blender --version` works in your terminal.

With stable Rust and Cargo installed, run the editor from the repository root.

```sh
cargo run --locked
```

If you have the **Linux x86-64 package**, extract it and run `./sprite-baker` from the extracted directory.

<details>
<summary>Linux dependencies and Blender setup</summary>

Tested on Ubuntu 24.04 with Rust 1.100 and Blender 5.3.1. The desktop editor runs on X11 or Wayland. On Ubuntu, install the native build dependencies with the following command.

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
  libxcb1-dev libfontconfig1-dev libfreetype-dev libwayland-dev libvulkan1
```

If Blender is outside your `PATH`, set `BLENDER` to the executable. Sprite Baker uses the Python interpreter and NumPy bundled with Blender.

```sh
export BLENDER=/path/to/blender
cargo run --locked -- gui examples/fox.glb
```

If the Linux file picker is unavailable, drop a model onto the window or paste its path with <kbd>Ctrl</kbd> + <kbd>V</kbd>.

</details>

### Make your first sprite sheet

1. **Open a model.** Pick a sample or drag in a file. Select a clip under **Animations**.
2. **Frame the action.** Choose **Side**, **3/4**, **Front**, **Isometric**, or **Top**. Fine-tune **Yaw** and **Elevation**. Enable **Center on X** to keep a character running in place while preserving the height of jumps.
3. **Pick the poses.** Set the frame count. Choose **Key poses** to capture changes in motion or **Uniform** for evenly spaced samples. Turn off **Loop** to include the last pose.
4. **Review and export.** Set the cell size, columns, and file format. Click the path in the bottom bar or drop a folder onto the window to choose a destination. Click **Export** to save the images and JSON manifest.

<details>
<summary>Keyboard shortcuts</summary>

| Action | Keys |
| --- | --- |
| Play or pause | <kbd>Space</kbd> |
| Step through frames | <kbd>←</kbd> <kbd>→</kbd> |
| Cancel a capture | <kbd>Esc</kbd> |
| Open a model | <kbd>Ctrl</kbd> + <kbd>O</kbd> |
| Export | <kbd>Ctrl</kbd> + <kbd>S</kbd> |

</details>

## CLI and AI agents

> Extract eight frames of Courier’s run from a three-quarter view. Save a four-column PNG sprite sheet and an animated GIF.

Install the command-line tools with `cargo install --path . --locked --no-default-features`. They run without a display server. Omit `--no-default-features` to install the editor too. If you’re using the Linux package, replace `sprite-baker` with `./sprite-baker` in the commands below.

```sh
sprite-baker inspect examples/courier.glb

sprite-baker bake examples/courier.glb --clip Run --frames 8 --columns 4 \
  --size 320 --yaw 32 --elevation 9 --format png,gif --out output/run
```

The command writes **courier-Run.png** (1280 × 640 px), **courier-Run.gif**, and **courier-Run.json** to `output/run/`. Read the sheet from left to right, starting with the top row.

![Eight poses from Courier’s run in two rows of four transparent cells](assets/courier.png)

**Baking several clips of one character?** Each bake zooms in on its own clip, so a jump ends up smaller than a run. Add `--fit all`, or a list such as `--fit Idle,Run,Jump`, to give every sheet the same scale and origin. The list must include every clip you bake with it.

**Already set up the camera in the editor?** Click **Copy CLI command** to repeat the capture in a POSIX shell. [AGENTS.md](AGENTS.md) explains how an AI agent can select a clip and verify the output.

<details>
<summary>Reading the JSON output</summary>

`inspect` lists the clips, frame ranges, and source frame rate. Exact clip names take precedence over aliases. If several clips match an alias, use the exact name. Omitting `--clip` selects the first entry returned by `inspect`.

`bake` writes the manifest to disk and stdout. Progress and errors go to stderr. Errors return a nonzero exit code. The manifest includes the camera settings, output paths, grid dimensions, and an entry for each frame. Here’s the first frame of Courier’s run.

```json
{
  "x": 0, "y": 0, "w": 320, "h": 320,
  "source_frame": 1.0,
  "duration_ms": 122,
  "origin": [159.3, 293.6]
}
```

`origin` is where the model's origin falls inside the cell, in pixels from its top-left corner. `pixels_per_unit`, at the top of the manifest, converts pixels to model units. Use both to draw every clip at the right size with its feet in the same place. With `--center-x`, `origin` still follows the model's movement, so use the one from the first frame for the whole clip.

Coordinates start at the top-left corner of the sheet. The final row may contain empty cells. The rectangles describe the sheet layout even when you request only an animated GIF. Use `duration_ms` to play the sequence at its original pace.

</details>

## Sample models

Edit any of the three original models in Blender. The linked clip names open the GIFs at the top of this page.

| Model | 3D files | Clips |
| --- | --- | --- |
| **Courier** | [GLB](examples/courier.glb) · [BLEND](examples/courier.blend) | [Run](docs/demos/courier-Run.gif), Jump, Idle |
| **Rover** | [GLB](examples/rover.glb) · [BLEND](examples/rover.blend) | Drive, [Jump](docs/demos/rover-Jump.gif), Idle |
| **Fox** | [GLB](examples/fox.glb) · [BLEND](examples/fox.blend) | [Run](docs/demos/fox-Run.gif), Idle |

<details>
<summary>Recreate the Rover and Fox animations</summary>

```sh
sprite-baker bake examples/rover.glb --clip Jump --frames 8 --columns 4 \
  --size 320 --yaw 42 --elevation 12 --format png,gif --out output/jump

sprite-baker bake examples/fox.glb --clip Run --frames 8 --columns 4 \
  --size 256 --yaw 18 --elevation 6 --format png,gif --out output/fox
```

Add `--once` to include the final landing pose and play the jump just once. Use `--fps 8` to set a fixed rate of eight frames per second.

</details>

## Output formats

Export several formats in a single pass with `--format png,gif,frames`.

| Option | Output |
| --- | --- |
| `png` | Transparent RGBA sprite sheet |
| `jpg` or `jpeg` | JPEG sheet on a white background |
| `webp` | Lossless WebP sheet |
| `gif` | Animated GIF with per-frame timing |
| `gif-sheet` | Static GIF of the full sheet |
| `frames` | One transparent PNG per frame |

GIF uses a limited palette, one-bit transparency, and timing in hundredths of a second. Choose PNG or WebP to preserve translucent edges.

> **Save each variation in a separate folder.** Sprite Baker names files after the model and clip. Repeating an export to the same destination replaces files with matching names. If a folder contains an older, longer PNG sequence, use the `files` list in the new manifest to identify the current frames.

## Technical reference

<details>
<summary>Pose selection, camera, and limits</summary>

**Key poses** (`--sampling adaptive`) evaluates the animation at subframe intervals. It projects 192 vertices from the deformed meshes into camera space, then compares their actual movement with the motion predicted by interpolating between the endpoints. It splits the intervals with the greatest error and accounts for their duration. This can catch the peak of a jump even when the character starts and finishes in the same pose.

**Uniform** (`--sampling uniform`) takes evenly spaced samples. Try this mode if the mesh topology changes or if animated materials change without moving the geometry.

The orthographic camera uses one scale across the sampled poses. With `--fit`, it uses every frame of each listed clip instead, so separate bakes match as long as they share the list, the size, the padding, `--center-x`, and the view. The bake fails if `--start` or `--end` reaches poses outside that framing. At 0° yaw it looks from −Y toward +Y, with Z pointing up. Only the selected frames are rendered. Loops skip the final endpoint to avoid duplicating the first pose. With `--once`, a capture of two or more frames includes both endpoints.

Use `--start` and `--end` to trim the clip in Blender frames. For a single pose, try `--frames 1 --start 10`. The CLI accepts 1–256 frames and square cells of 16–2048 px, up to 64 megapixels of captured frames. Increasing `--samples` reduces Cycles noise and increases render time. Run `sprite-baker bake --help` for all options.

</details>

<details>
<summary>Model imports and compatibility</summary>

The Blender bridge supports GLB/glTF, BLEND, FBX, Alembic, and USD/USDA/USDC/USDZ. Use OBJ, STL, or PLY for static captures. For other formats, convert the model to GLB or save a BLEND file with the animation included. Keep linked files and textures accessible.

Compatibility depends on Blender’s importers, the materials, and the animation tracks. Sprite Baker detects NLA tracks, active actions, FBX takes, and individual actions compatible with a single armature. For clips that combine several tracks, physics, or constraints, use the `@scene` timeline of a BLEND file and specify the desired frame range.

The camera frames all visible meshes under studio lighting. Hide any scenery you want to exclude. Automatic script execution is disabled. If your rig depends on scripts, you may need to bake its animation before exporting.

</details>

<details>
<summary>Development, tests, and sample generation</summary>

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored
cargo test --locked --no-default-features -- --include-ignored
```

The last two commands run Blender to check dimensions, transparency, distinct poses, and the frame counts of animated and static GIFs.

With Blender and the CLI installed, run the following commands from the repository root to regenerate the sample models and the editor’s cached previews. This replaces the existing files.

```sh
blender --background --factory-startup --python-exit-code 1 -P blender/examples.py
python3 blender/previews.py sprite-baker
```

</details>
