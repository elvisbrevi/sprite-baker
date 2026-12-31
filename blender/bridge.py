"""One Blender process per job. Rust chooses the samples and encodes the sprites."""

import json
import math
import sys
import traceback
from pathlib import Path

import bpy
import numpy as np
from mathutils import Euler, Vector

work = Path(sys.argv[-1])
config = json.loads((work / "request.json").read_text(encoding="utf-8"))


def emit(event):
    print("\nSPRITE_BAKER " + event, flush=True)


def send(name, data):
    (work / name).write_text(json.dumps(data, allow_nan=False), encoding="utf-8")


def load(path):
    ext = path.suffix.lower()
    if ext == ".blend":
        bpy.ops.wm.open_mainfile(filepath=str(path), load_ui=False, use_scripts=False)
        return
    bpy.ops.wm.read_factory_settings(use_empty=True)
    wm = bpy.ops.wm
    importers = {
        ".glb": bpy.ops.import_scene.gltf,
        ".gltf": bpy.ops.import_scene.gltf,
        ".fbx": bpy.ops.import_scene.fbx,
        ".abc": wm.alembic_import,
        ".usd": wm.usd_import,
        ".usda": wm.usd_import,
        ".usdc": wm.usd_import,
        ".usdz": wm.usd_import,
        ".obj": wm.obj_import,
        ".stl": wm.stl_import,
        ".ply": wm.ply_import,
    }
    if ext not in importers:
        raise ValueError(f"Unsupported format '{ext}'. Convert the file to GLB or BLEND.")
    if "FINISHED" not in importers[ext](filepath=str(path)):
        raise ValueError(f"Could not import {path.name}")


def catalogue(scene):
    # NLA names are shared by all the objects/shape keys in a glTF animation.
    owners = set(scene.objects)
    for obj in scene.objects:
        if obj.data:
            owners.add(obj.data)
            if keys := getattr(obj.data, "shape_keys", None):
                owners.add(keys)
    animated = [obj.animation_data for obj in sorted(owners, key=lambda x: x.name) if obj.animation_data]
    # The FBX importer splits one take into Object|Take actions. A take must
    # be played on all its nodes, over its actual key range, not frames 1..250.
    if config["model"].lower().endswith(".fbx"):
        takes = {}
        for action in bpy.data.actions:
            if len(action.slots) != 1:
                continue
            slot = action.slots[0]
            for owner in owners:
                prefix = owner.name + "|"
                if action.name.startswith(prefix) and owner.id_type == slot.target_id_type:
                    takes.setdefault(action.name[len(prefix) :], []).append((owner, action, slot))
                    break
        if takes:

            def select_take(name):
                for anim in animated:
                    anim.action = None
                    anim.use_nla = False
                for owner, action, slot in takes[name]:
                    anim = owner.animation_data_create()
                    anim.action = action
                    anim.action_slot = slot

            return {
                name: (
                    min(a.frame_range[0] for _, a, _ in bindings),
                    max(a.frame_range[1] for _, a, _ in bindings),
                )
                for name, bindings in sorted(takes.items())
            }, select_take
    tracks = {}
    used = set()
    for anim in animated:
        for track in anim.nla_tracks:
            for strip in track.strips:
                tracks.setdefault(track.name, []).extend([strip.frame_start, strip.frame_end])
                used.add(strip.action)
    clips = {name: (min(times), max(times)) for name, times in sorted(tracks.items())}
    active = {a.action for a in animated if a.action and a.action not in used}
    rigs = [o for o in scene.objects if o.type == "ARMATURE"]
    loose = {}
    if len(rigs) == 1:
        for act in bpy.data.actions:
            if act in used or act in active or act.name in clips:
                continue
            if len(act.slots) == 1 and act.slots[0].target_id_type == "OBJECT":
                loose[act.name] = act
                clips[act.name] = tuple(act.frame_range)
    for act in sorted(active, key=lambda a: a.name):
        clips.setdefault(act.name, tuple(act.frame_range))
    # An active timeline can combine multiple actions, constraints or cached physics.
    if not clips or len(active) > 1 or config["model"].lower().endswith(".blend"):
        clips.setdefault("@scene", (scene.frame_start, scene.frame_end))
    preferred = next((a.action.name for a in animated if a.action and a.action.name in tracks), None)
    if preferred is None:
        preferred = next(
            (t.name for a in animated for t in a.nla_tracks if not t.mute and t.name in tracks), None
        )
    if not preferred and (len(active) > 1 or not clips):
        preferred = "@scene"
    if preferred in clips:
        clips = {preferred: clips[preferred], **clips}

    def select(name):
        if name == "@scene":
            return
        for anim in animated:
            for track in anim.nla_tracks:
                track.is_solo = False
                track.mute = track.name != name
            if anim.action and (name in tracks or anim.action.name != name):
                anim.action = None
            anim.use_nla = True
        if name in loose:
            anim = rigs[0].animation_data_create()
            anim.action = loose[name]
            anim.action_slot = loose[name].slots[0]

    return clips, select


def set_time(scene, frame):
    base = math.floor(frame)
    scene.frame_set(base, subframe=frame - base)


def measure(scene, basis, samples, skip_hidden=False):
    # Sample actual deformed geometry, including parent transforms and shape keys.
    # Keep corresponding vertices in the same order across samples.
    low = np.full(3, np.inf)
    high = -low
    features, shifts = [], []
    for frame in samples:
        set_time(scene, frame)
        graph = bpy.context.evaluated_depsgraph_get()
        meshes = []
        for item in graph.object_instances:
            obj = item.object
            if obj.hide_render or obj.type != "MESH" or not item.show_self:
                continue
            vertices = obj.data.vertices
            if not len(vertices):
                continue
            transform = np.array(basis.inverted() @ item.matrix_world, dtype=np.float32)
            coords = np.empty((len(vertices), 3), dtype=np.float32)
            vertices.foreach_get("co", coords.ravel())
            meshes.append(coords @ transform[:3, :3].T + transform[:3, 3])
        if not meshes:
            if skip_hidden:
                continue
            raise ValueError(
                "No visible meshes found. Check the model and collection visibility settings."
            )
        points = np.concatenate(meshes)
        shift = float((points[:, 0].max() + points[:, 0].min()) * 0.5) if config["center_x"] else 0.0
        shifts.append(shift)
        points[:, 0] -= shift
        low = np.minimum(low, points.min(axis=0))
        high = np.maximum(high, points.max(axis=0))
        idx = np.linspace(0, len(points) - 1, 192, dtype=int)
        features.append(points[idx, :2].flatten().tolist())
    return features, shifts, low, high


def setup(scene, basis, center, span):
    # Ignore imported lights, compositing graphs and saved render crops.
    for obj in scene.objects:
        if obj.type == "LIGHT":
            obj.hide_render = True
    r = scene.render
    r.engine = "CYCLES"
    r.use_compositing = r.use_sequencer = r.use_border = r.use_motion_blur = False
    r.resolution_x = r.resolution_y = config["size"]
    r.resolution_percentage = 100
    r.pixel_aspect_x = r.pixel_aspect_y = 1
    r.film_transparent = True
    r.image_settings.file_format = "PNG"
    r.image_settings.color_mode = "RGBA"
    r.image_settings.color_depth = "8"
    r.use_persistent_data = True
    scene.cycles.device = "CPU"
    scene.cycles.samples = config["samples"]
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 5
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"
    scene.view_settings.exposure = 0
    scene.view_settings.gamma = 1
    scene.world = bpy.data.worlds.new("Studio")
    scene.world.color = (0.62, 0.68, 0.8)
    for i, (angles, energy, color) in enumerate(
        [
            ((0.78, 0, 0.80), 2.35, (1, 0.93, 0.82)),
            ((1.18, 0, -1.20), 0.9, (0.77, 0.86, 1)),
            ((1.12, 0, 3.08), 2.55, (1, 0.96, 0.88)),
        ]
    ):
        sun = bpy.data.lights.new(f"Sun {i}", "SUN")
        sun.energy, sun.angle, sun.color = energy, 0.34, color
        lamp = bpy.data.objects.new(sun.name, sun)
        scene.collection.objects.link(lamp)
        lamp.rotation_euler = Euler(angles)
    camera = bpy.data.cameras.new("Orthographic")
    camera.type = "ORTHO"
    camera.ortho_scale = max(span[:2]) / (1 - 2 * config["padding"])
    distance = max(span) * 2
    camera.clip_start, camera.clip_end = max(0.00001, distance / 10000), distance * 3
    scene.camera = bpy.data.objects.new(camera.name, camera)
    scene.collection.objects.link(scene.camera)
    scene.camera.rotation_euler = basis.to_euler()
    center.z += distance
    return scene.camera


def run():
    load(Path(config["model"]))
    scene = bpy.context.scene
    clips, select = catalogue(scene)
    send(
        "info.json",
        {
            "fps": scene.render.fps / scene.render.fps_base,
            "clips": [{"name": k, "start": v[0], "end": v[1]} for k, v in clips.items()],
        },
    )
    if config.get("inspect"):
        return
    emit("catalog")
    request = json.loads(input())
    basis = (
        Euler((math.radians(90 - config["elevation"]), 0, math.radians(config["yaw"])))
        .to_matrix()
        .to_4x4()
    )
    # Properties a clip does not key keep the pose of the previous one, so every
    # clip in the framing starts from a freshly loaded scene.
    bounds = []
    for name, samples in request["fit"]:
        select(name)
        bounds += measure(scene, basis, samples, skip_hidden=True)[2:]
        load(Path(config["model"]))
        scene = bpy.context.scene
        select = catalogue(scene)[1]
    select(request["name"])
    frames = request["frames"]
    features, shifts, *own = measure(scene, basis, frames)
    bounds = bounds or own
    low, high = np.min(bounds[::2], axis=0), np.max(bounds[1::2], axis=0)
    span = high - low
    if max(span[:2]) <= 1e-8:
        raise ValueError("The geometry has no visible area at this camera angle.")
    center = Vector((low + high) * 0.5)
    send("motion.json", features)
    emit("motion")
    indices = json.loads(input())
    middle = center.copy()
    camera = setup(scene, basis, center, span)
    # Where the world origin lands in each cell, in pixels from the top left.
    scale = config["size"] / camera.data.ortho_scale
    half = config["size"] / 2
    # Widening the framing here would give this bake a scale of its own.
    reach = np.abs(np.array(own) - np.array(middle))[:, :2].max() * scale
    if reach > half + 1:
        raise ValueError(
            "The captured poses fall outside the --fit framing. "
            "Keep --start and --end inside the clip, or bake without --fit."
        )
    send(
        "framing.json",
        {
            "pixels_per_unit": scale,
            "origins": [
                [half - (middle.x + shifts[i]) * scale, half + middle.y * scale] for i in indices
            ],
        },
    )
    for n, i in enumerate(indices):
        set_time(scene, frames[i])
        scene.camera = camera
        camera.location = basis @ (center + Vector((shifts[i], 0, 0)))
        scene.render.filepath = str(work / f"{n}.png")
        bpy.ops.render.render(write_still=True)
        emit(f"render {n + 1}")


try:
    run()
except Exception as error:
    (work / "error.txt").write_text(str(error), encoding="utf-8")
    traceback.print_exc()
    raise
