# Extract sprites with Sprite Baker

Use the headless CLI when asked to extract an animation from a model. Call `sprite-baker` if installed, or `./sprite-baker` from the Linux package directory. From a source checkout, you can use `cargo run --locked --quiet --no-default-features --` instead. Blender must be on `PATH` or specified by the `BLENDER` environment variable.

1. Run `sprite-baker inspect "path/to/model.glb"` and read `clips` from the JSON on stdout. Match the request to an exact clip name. If several clips fit and the request does not distinguish them, present the choices.
2. Use `bake` with the requested frame count. For “Extract Courier’s run as an eight-frame sprite sheet and an animated GIF,” run `sprite-baker bake examples/courier.glb --clip Run --frames 8 --columns 4 --size 320 --yaw 32 --elevation 9 --format png,gif --out output/run`.
3. Use `--once` to include the final pose of a one-shot action, `--center-x` to keep a character running in place, and `--yaw` and `--elevation` to adjust the view. The default mode selects key poses. Use `--sampling uniform` for evenly spaced samples or `--frames 1 --start N` for a still pose.
4. When a character needs more than one clip, pass the same `--fit all` (or the same list, with every clip you bake in it), `--size`, `--padding`, `--yaw`, and `--elevation` to every bake, and `--center-x` to all of them or none. Otherwise each sheet gets its own zoom and the character changes size between animations. Place each cell with `origin` and `pixels_per_unit` from the manifest instead of measuring the drawing. With `--center-x`, use the first frame's `origin` for the whole clip, because the later ones follow the movement it removed.
5. Choose a destination that preserves any versions the user wants to keep. Request all formats in one comma-separated list. Use `gif` for an animation, `gif-sheet` for a static sheet, and `frames` for individual PNGs. Other sheet formats include `png`, `webp`, and `jpg`.
6. Verify the exit code, the length of `frames`, the dimensions, and the orientation of the sheet. Return the outputs listed in `files` and the JSON file at `manifest`. Progress goes to stderr. If the import fails, report the Blender error and the model format.

To build a model for baking, or to bake a full set of animations for a game, follow [the project skill](.claude/skills/sprite-baker/SKILL.md).
