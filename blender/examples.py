"""Build the three original, articulated demo models. Run with Blender in background mode."""

from math import cos, pi, sin
from math import radians as rad
from pathlib import Path

import bpy

OUT = Path(__file__).resolve().parents[1] / "examples"
OUT.mkdir(exist_ok=True)
ink, tire, steel, white = "142137", "212938", "536583", "FCF5DF"
orange, gold, mint, glass = "FC5722", "FFAD18", "15DAB9", "092138"
red, fox, cream = "E82924", "F45B12", "FFE5B5"
Y = (0, 0, 0)
T = 2 * pi


def material(hexcode):
    if m := bpy.data.materials.get(hexcode):
        return m
    m = bpy.data.materials.new(hexcode)
    m.use_nodes = True
    color = tuple((k / 255) ** 2.2 for k in bytes.fromhex(hexcode)) + (1,)
    m.diffuse_color = color
    shader = m.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = 0.25 if hexcode == glass else 0.55
    if hexcode == "68FFFE":
        shader.inputs["Emission Color"].default_value = color
        shader.inputs["Emission Strength"].default_value = 1.8
    return m


def place(obj, parent, name, pos, color=None, rot=Y):
    obj.name, obj.parent, obj.location = name, parent, pos
    obj.rotation_euler = tuple(map(rad, rot))
    if color:
        obj.data.materials.append(material(color))
    return obj


def joint(parent, name, xyz):
    obj = bpy.data.objects.new(name, None)
    bpy.context.collection.objects.link(obj)
    obj.empty_display_size = 0.08
    return place(obj, parent, name, xyz)


def box(parent, pos, dims, c, bevel=0.04, rot=Y):
    bpy.ops.mesh.primitive_cube_add(size=1)
    obj = place(bpy.context.object, parent, "Panel", pos, c, rot)
    obj.scale = dims
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel:
        edge = obj.modifiers.new("Round", "BEVEL")
        edge.width, edge.segments = bevel, 4
    return obj


def oval(parent, pos, dims, c, rot=Y, faceted=False):
    if faceted:
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=0.5)
    else:
        bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=16, radius=0.5)
        bpy.ops.object.shade_smooth()
    obj = place(bpy.context.object, parent, "Shell", pos, c, rot)
    obj.scale = dims
    return obj


def disc(parent, pos, r, depth, c, rot=(90, 0, 0), sides=32):
    bpy.ops.mesh.primitive_cylinder_add(vertices=sides, radius=r, depth=depth)
    obj = place(bpy.context.object, parent, "Disc", pos, c, rot)
    edge = obj.modifiers.new("Round", "BEVEL")
    edge.width, edge.segments = min(r * 0.09, depth * 0.21), 2
    return obj


def key(obj, frame, angle, pos=None):
    obj.rotation_euler[1] = rad(angle)
    obj.keyframe_insert(data_path="rotation_euler", frame=frame)
    if pos is not None:
        obj.location = pos
        obj.keyframe_insert(data_path="location", frame=frame)


def clips(name, animations, pose):
    scene = bpy.context.scene
    scene.render.fps = 24
    scene.frame_start, scene.frame_end = 1, animations[0][1] + 1
    for index, (clip, length) in enumerate(animations):
        for f in range(length + 1):
            pose(clip, f + 1, T * f / length)
        for obj in scene.objects:
            anim = obj.animation_data
            if anim and anim.action:
                action = anim.action
                action.name = f"{obj.name} | {clip}"
                anim.action = None
                track = anim.nla_tracks.new()
                track.name = clip
                track.strips.new(clip, 1, action)
                track.mute = index != 0
    scene.frame_set(1)
    bpy.ops.object.select_all(action="DESELECT")
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT / f"{name}.blend"), compress=True)
    bpy.ops.export_scene.gltf(
        filepath=str(OUT / f"{name}.glb"),
        export_format="GLB",
        export_animation_mode="NLA_TRACKS",
        export_apply=True,
        export_frame_range=False,
        export_force_sampling=True,
        export_yup=True,
    )


def courier():
    body = joint(None, "Core", (0, 0, 1.07))
    box(body, (0, 0, 0.26), (0.58, 0.72, 0.67), ink, 0.20)
    box(body, (0.05, 0, 0.40), (0.64, 0.79, 0.48), gold, 0.17)
    box(body, (0.373, 0, 0.40), (0.065, 0.38, 0.18), ink, 0.035)
    box(body, (0.411, 0, 0.40), (0.02, 0.22, 0.055), "68FFFE")
    box(body, (-0.35, 0, 0.31), (0.22, 0.58, 0.58), steel, 0.07)
    box(body, (-0.47, 0, 0.31), (0.06, 0.39, 0.26), orange, 0.03)
    head = joint(body, "Helmet", (0.06, 0, 0.75))
    box(head, (0, 0, 0.29), (1, 1.10, 0.89), white, 0.31)
    box(head, (0.31, 0, 0.25), (0.59, 1.12, 0.61), glass, 0.247)
    box(head, (-0.03, 0, 0.73), (0.56, 0.17, 0.025), gold, 0.012)
    disc(head, (-0.33, 0, 0.83), 0.026, 0.33, ink, (0, -23, 0))
    oval(head, (-0.40, 0, 1.01), (0.14,) * 3, orange)
    disc(body, (0, 0, 0.694), 0.446, 0.154, mint, Y)
    scarf = joint(body, "Scarf", (-0.3, 0, 0.72))
    box(scarf, (-0.328, 0, 0), (0.72, 0.17, 0.176), mint, 0.06)
    tip = joint(scarf, "Ribbon", (-0.63, 0, 0))
    box(tip, (-0.24, 0, 0.0), (0.55, 0.15, 0.155), mint, 0.045)
    box(tip, (-0.4, 0, 0), (0.058, 0.162, 0.163), white, 0.01)
    limbs = []
    for s in [-1, 1]:
        box(head, (0.602, s * 0.238, 0.255), (0.048, 0.08, 0.221), "68FFFE", 0.034)
        for y, r, c in [(0.526, 0.23, ink), (0.59, 0.179, orange), (0.63, 0.10, gold)]:
            disc(head, (-0.12, s * y, 0.29), r, 0.09, c)
        shoulder = joint(body, "Shoulder", (0, s * 0.47, 0.44))
        oval(shoulder, Y, (0.34,) * 3, orange)
        box(shoulder, (0, 0, -0.2), (0.187, 0.20, 0.43), ink, 0.08)
        arm = joint(shoulder, "Elbow", (0, 0, -0.39))
        disc(arm, Y, 0.127, 0.22, steel)
        box(arm, (0, 0, -0.19), (0.32, 0.305, 0.39), white, 0.095)
        box(arm, (0, 0, -0.33), (0.33, 0.32, 0.086), orange, 0.042)
        box(arm, (0, 0, -0.46), (0.316, 0.32, 0.251), ink, 0.085)
        thigh = joint(body, "Hip", (0, s * 0.212, 0))
        box(thigh, (0, 0, -0.205), (0.246, 0.24, 0.52), steel, 0.09)
        leg = joint(thigh, "Knee", (0, 0, -0.44))
        disc(leg, Y, 0.148, 0.295, ink)
        disc(leg, (0, s * 0.15, 0), 0.087, 0.032, gold)
        box(leg, (0, 0, -0.24), (0.32, 0.315, 0.363), white, 0.08)
        box(leg, (0.07, 0, -0.455), (0.525, 0.36, 0.26), orange, 0.079)
        box(leg, (0.07, 0, -0.57), (0.56, 0.374, 0.108), ink, 0.037)
        limbs.append((s, shoulder, arm, thigh, leg))

    def pose(clip, f, t):
        running, jumping = clip == "Run", clip == "Jump"
        leap = sin(t / 2) ** 2
        key(
            body,
            f,
            12 if running else 5 * leap if jumping else 2 * cos(t),
            (
                0,
                0,
                1.056 + (0.081 * cos(2 * t) if running else 1.05 * leap if jumping else 0.024 * sin(t)),
            ),
        )
        key(head, f, -8 + 3 * cos(2 * t) if running else -15 * leap if jumping else -4 * cos(t))
        key(scarf, f, (-6 if running else -36) + 11 * sin(2 * t))
        key(tip, f, 18 * cos(2 * t))
        for s, shoulder, arm, thigh, leg in limbs:
            step = s * sin(t)
            key(
                shoulder,
                f,
                24 + 59 * step
                if running
                else (-127 if s > 0 else 65) * leap
                if jumping
                else s * 5 * sin(t),
            )
            key(arm, f, -70 - 14 * step if running else -23)
            bend = 10 + 78 * max(0, s * cos(t)) if running else 77 * leap if jumping else 9 + 4 * cos(t)
            key(thigh, f, -25 - 53 * step if running else (-42 + 36 * s) * leap if jumping else -5)
            key(leg, f, bend)

    clips("courier", [("Run", 20), ("Jump", 30), ("Idle", 48)], pose)


def rover():
    body = joint(None, "Chassis", (0, 0, 0.57))
    box(body, Y, (2.99, 1.40, 0.43), ink, 0.16)
    box(body, (0.06, 0, 0.23), (3.06, 1.53, 0.46), mint, 0.12)
    box(body, (-0.20, 0, 0.61), (1.69, 1.33, 0.72), glass, 0.235)
    box(body, (-0.27, 0, 0.947), (1.58, 1.337, 0.144), mint, 0.071)
    box(body, (1.57, 0, 0.217), (0.10, 0.72, 0.27), ink, 0.04)
    box(body, (1.57, 0, -0.066), (0.224, 1.684, 0.183), steel, 0.06)
    box(body, (-1.56, 0, 0.06), (0.24, 1.5, 0.184), gold, 0.05)
    box(body, (-1.446, 0, 0.864), (0.42, 1.688, 0.124), gold, 0.04, (0, 10, 0))
    wheels = []
    for s in [-1, 1]:
        box(body, (-1.42, s * 0.54, 0.57), (0.116, 0.08, 0.63), steel, 0.025)
        box(body, (1.534, s * 0.54, 0.273), (0.155, 0.276, 0.189), "68FFFE")
        box(body, (-1.433, s * 0.628, 0.28), (0.165, 0.249, 0.15), red)
        box(body, (-0.192, s * 0.66, 0.65), (0.109, 0.067, 0.628), mint)
        box(body, (0.99, s * 0.146, 0.463), (1, 0.19, 0.015), gold, 0.004)
        box(body, (-0.25, s * 0.146, 1.022), (1.41, 0.19, 0.015), gold, 0.004)
        box(body, (-0.03, s * 0.77, 0.146), (0.77, 0.098, 0.60), white, 0.044)
        disc(body, (0.015, s * 0.829, 0.155), 0.245, 0.026, ink)
        box(body, (0.02, s * 0.849, 0.15), (0.08, 0.028, 0.30), gold, 0.01, (0, 16, 0))
        for x in [-1.035, 1.035]:
            box(body, (x, 0.77 * s, 0.36), (1.096, 0.35, 0.16), ink, 0.07)
            wheel = joint(None, "Wheel", (x, s * 0.85, 0.49))
            wheels.append(wheel)
            for y, r, d, c in [
                (0, 0.473, 0.437, tire),
                (0.207, 0.337, 0.074, steel),
                (0.243, 0.257, 0.081, ink),
                (0.283, 0.111, 0.064, gold),
            ]:
                disc(wheel, (0, y * s, 0), r, d, c)
            for i in range(16):
                a = T * i / 16
                box(
                    wheel,
                    (0.464 * sin(a), 0, 0.464 * cos(a)),
                    (0.119, 0.44, 0.064),
                    ink,
                    0.017,
                    (0, i * 22.5, 0),
                )
            for i in range(5):
                a = T * i / 5
                box(
                    wheel,
                    (0.17 * sin(a), s * 0.286, 0.17 * cos(a)),
                    (0.069, 0.035, 0.192),
                    gold,
                    0.01,
                    (0, i * 72, 0),
                )

    def pose(clip, f, t):
        hop = sin(t / 2) ** 2 if clip == "Jump" else 0
        key(body, f, -18 * sin(t) if hop else 2 * sin(2 * t), (0, 0, 0.565 + 0.046 * cos(2 * t) + hop))
        for w in wheels:
            key(w, f, 0 if clip == "Idle" else 360 * t / T, (w.location.x, w.location.y, 0.49 + hop))

    clips("rover", [("Drive", 24), ("Jump", 30), ("Idle", 36)], pose)


def vulpine():
    body = joint(None, "Spine", (0, 0, 0.844))

    def fur(parent, p, d, c, rot=Y):
        return oval(parent, p, d, c, rot, True)

    fur(body, Y, (1.57, 0.63, 0.724), fox)
    fur(body, (0.419, 0, 0.068), (0.784, 0.673, 0.854), cream)
    fur(body, (0.457, 0, 0.239), (0.75, 0.69, 0.757), fox)
    head = joint(body, "Head", (0.59, 0, 0.397))
    fur(head, (0.116, 0, 0.142), (0.836, 0.793, 0.712), fox)
    fur(head, (0.302, 0, -0.006), (0.758, 0.707, 0.377), cream)
    fur(head, (0.479, 0, 0.061), (0.515, 0.439, 0.256), fox)
    fur(head, (0.713, 0, 0.075), (0.164, 0.191, 0.14), ink)
    tail = joint(body, "Brush", (-0.54, 0, 0.07))
    fur(tail, (-0.56, 0, 0), (1.31, 0.484, 0.501), fox)
    fur(tail, (-1.093, 0, 0), (0.711, 0.386, 0.40), cream)
    legs = []
    for s in [-1, 1]:
        for y, r, d, c in [
            (0.26, 0.222, 0.574, ink),
            (0.25, 0.208, 0.512, fox),
            (0.284, 0.122, 0.37, cream),
        ]:
            bpy.ops.mesh.primitive_cone_add(vertices=5, radius1=r, depth=d)
            place(
                bpy.context.object,
                head,
                "Ear",
                (0.038 if c == ink else 0.094 if c == fox else 0.162, s * y, 0.473),
                c,
                (-s * 17, -12, 0),
            )
        fur(head, (0.377, s * 0.273, 0.19), (0.118, 0.088, 0.15), ink)
        fur(head, (0.408, s * 0.304, 0.221), (0.047,) * 3, white)
        for end in [-1, 1]:
            thigh = joint(body, "Haunch", (0.466 * end, s * 0.188, 0))
            fur(thigh, (0, 0, -0.17), (0.346 if end < 0 else 0.232, 0.22, 0.532), fox)
            shin = joint(thigh, "Hock", (0, 0, -0.354))
            fur(shin, (0, 0, -0.187), (0.155, 0.158, 0.522), tire)
            fur(shin, (0.049, 0, -0.407), (0.287, 0.178, 0.15), ink)
            legs.append((s, end, thigh, shin))

    def pose(clip, f, t):
        run = clip == "Run"
        key(
            body,
            f,
            -6 * sin(2 * t) if run else 0,
            (0, 0, 0.83 + (0.096 * cos(2 * t) if run else 0.019 * sin(t))),
        )
        key(head, f, 6 * sin(2 * t) if run else -11 * sin(t))
        key(tail, f, 11 + 16 * cos(2 * t) if run else -9 + 24 * cos(t))
        for s, end, thigh, shin in legs:
            step = t + (0.38 * s if end > 0 else -0.45 * s)
            key(thigh, f, end * (49 * sin(step) - 14) if run else -5 * end)
            key(shin, f, end * (23 + 46 * max(0, cos(step))) if run else 10 * end)

    clips("fox", [("Run", 18), ("Idle", 42)], pose)


for builder in (courier, rover, vulpine):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    builder()
