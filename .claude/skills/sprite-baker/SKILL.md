---
name: sprite-baker
description: Turn a 3D model into game-ready 2D sprite sheets with the sprite-baker CLI. Use when asked to bake, extract, or render sprites or a sprite sheet from a GLB, FBX, BLEND, or other 3D file, to give a character several animations that match in size and position, or to script a Blender model whose clips will be baked.
---

# Sprite Baker

[AGENTS.md](../../../AGENTS.md) covers a single bake: inspect, pick the clip, bake, verify. Read it first. This skill covers a full animation set and the models themselves.

## Bake a full set

```sh
model=hero.blend
# @scene is the whole timeline, which every .blend file lists as a clip
sprite-baker inspect "$model" | jq -r '.clips[].name | select(. != "@scene")' | while IFS= read -r clip; do
  sprite-baker bake "$model" --clip "$clip" --fit all --frames 8 --columns 4 \
    --size 256 --elevation 10 --out sheets
done
```

- `--fit all` keeps one scale and origin across the set. `--size`, `--padding`, `--yaw`, `--elevation`, and `--center-x` must also stay the same.
- Leave a clip out of the list (`--fit Idle,Run`) when its reach would shrink the rest, such as a projectile that crosses the screen. Bake it without `--fit` and scale it with `pixels_per_unit`.
- Loops drop the last pose, which repeats the first. Pass `--once` for actions that end somewhere else: a hit, a fall, a death.
- The default sampling picks uneven moments. If the game plays every frame for the same time, use `--sampling uniform`. Otherwise, use each frame's `duration_ms`.
- To draw a frame at `feet`, put its `origin` there and divide the cell size by `pixels_per_unit`. For a clip that travels and was baked with `--center-x`, use the first frame's `origin` in every cell, or the character slides again.

## Model for baking

Use `blender/examples.py` as the reference for building and animating models from a script.

- The camera looks from −Y toward +Y, with +Z up and the feet at the world origin. A character that faces +X, like the ones in the examples, shows its side at `--yaw 0` and its front at `--yaw 90`, which matches the editor's buttons. One that faces −Y shows its front at `--yaw 0`.
- Save one NLA track per clip, named after the clip, with every strip starting at frame 1. Mute all but the first.
- In every clip, key every property that any clip animates, even at its rest value. A property left out keeps whatever value the scene last had.
- For a drawn look, use emission materials. They need few `--samples` and don't depend on the lights, which are set by the bridge.
- `blender/bridge.py` ignores objects hidden from render, so `hide_render` keys can swap parts between poses. Bake those clips with `--sampling uniform`, because adaptive sampling compares the same vertices across the clip.

## Check the result

Look at the sheet before delivering it, on a mid-tone background: transparent pixels hide missing limbs and dark outlines. Check for poses cut at the cell edge, a limb inside the body, frames that look the same, and a loop that jumps between its last and first pose.

## Change the tool

`src/main.rs` defines the options, `src/blender.rs` builds the job, `blender/bridge.py` measures and renders, `src/motion.rs` picks poses, and `src/export.rs` writes the sheets and the manifest. Run `cargo test`, then `cargo test -- --ignored` with Blender on `PATH`. The editor also builds a `Capture`, so check the default features with `cargo clippy --all-targets`.
