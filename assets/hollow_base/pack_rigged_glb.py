"""Empacota o personagem riggado do Mixamo (A-pose) + 25 animações retargetadas
(Sword&Shield + GreatSword + BlockMove + Roll) em
`/home/dtgi/Projetos/JackSouls/apps/web/public/models/hollow_rigged.glb`.

Resolve 3 problemas críticos do Mixamo Pack:
1. Packs 'Without Skin' vêm em T-pose, enquanto o personagem base está em A-pose (~63° nos braços).
   Cada frame é retargetado exatamente de T-pose -> A-pose preservando a torção original da malha.
2. Normaliza FPS (packs 30fps -> 60fps; Roll 60fps -> 60fps) para velocidade real.
3. Sintetiza `ss_BlockMove` e `gs_BlockMove` combinando pernas de `walk` + tronco/braços de `block`.
"""
import pathlib
import mathutils
import bpy

ROOT = pathlib.Path("/home/dtgi/Projetos/JackSouls/assets/hollow_base")
SS = ROOT / "anims/sword_shield"
GS = ROOT / "anims/great_sword"
ROLLS = ROOT / "anims/rolls"
OUT_GLB = pathlib.Path("/home/dtgi/Projetos/JackSouls/apps/web/public/models/hollow_rigged.glb")
OUT_BLEND = ROOT / "output/hollow_rigged.blend"

BASE_FBX = SS / "hollow_base_for_mixamo.fbx"
TARGET_FPS = 60.0

CLIPS = {
    # Com escudo (Sword & Shield)
    "ss_Idle":         SS / "sword and shield idle (2).fbx",
    "ss_Move":         SS / "sword and shield run.fbx",
    "ss_AttackLight":  SS / "sword and shield slash.fbx",
    "ss_AttackLight2": SS / "sword and shield slash (5).fbx",
    "ss_AttackHeavy":  SS / "sword and shield attack (2).fbx",
    "ss_Block":        SS / "sword and shield block idle.fbx",
    "ss_Parry":        SS / "sword and shield block (2).fbx",
    "ss_Hitstun":      SS / "sword and shield impact.fbx",
    "ss_Parried":      SS / "sword and shield impact (2).fbx",
    "ss_Dead":         SS / "sword and shield death.fbx",
    "ss_Airborne":     SS / "sword and shield jump.fbx",
    # Sem escudo (2 mãos / Great Sword)
    "gs_Idle":         GS / "great sword idle (5).fbx",
    "gs_Move":         GS / "great sword run.fbx",
    "gs_AttackLight":  GS / "great sword slash.fbx",
    "gs_AttackLight2": GS / "great sword slash (5).fbx",
    "gs_AttackHeavy":  GS / "great sword attack.fbx",
    "gs_Block":        GS / "great sword blocking.fbx",
    "gs_Parry":        GS / "great sword blocking (2).fbx",
    "gs_Hitstun":      GS / "great sword impact.fbx",
    "gs_Parried":      GS / "great sword impact (2).fbx",
    "gs_Dead":         GS / "two handed sword death.fbx",
    "gs_Airborne":     GS / "great sword jump.fbx",
    # Compartilhado (já baixado With Skin em A-pose @ 60fps)
    "Roll":            ROLLS / "Sprinting Forward Roll.fbx",
}

# Clipes compostos: pernas de walk + tronco/braços de block
COMPOSITE_CLIPS = {
    "ss_BlockMove": (SS / "sword and shield walk.fbx", SS / "sword and shield block idle.fbx"),
    "gs_BlockMove": (GS / "great sword walk.fbx",      GS / "great sword blocking.fbx"),
}

IN_PLACE_CLIPS = {
    "ss_Move", "gs_Move", "ss_BlockMove", "gs_BlockMove", "Roll",
    "ss_AttackLight", "ss_AttackLight2", "ss_AttackHeavy",
    "gs_AttackLight", "gs_AttackLight2", "gs_AttackHeavy",
}

LOWER_BODY_BONES = {
    "mixamorig:Hips",
    "mixamorig:LeftUpLeg", "mixamorig:LeftLeg", "mixamorig:LeftFoot", "mixamorig:LeftToeBase",
    "mixamorig:RightUpLeg", "mixamorig:RightLeg", "mixamorig:RightFoot", "mixamorig:RightToeBase",
}


def compute_rest_corrections(arm_src, arm_dst):
    """Pré-calcula a matriz de alinhamento shortest-arc (T-pose -> A-pose) por osso."""
    corr = {}
    for b_dst in arm_dst.data.bones:
        name = b_dst.name
        if name not in arm_src.data.bones:
            continue
        Rd_rest = b_dst.matrix_local.to_3x3()
        Rs_rest = arm_src.data.bones[name].matrix_local.to_3x3()
        yd = (Rd_rest @ mathutils.Vector((0.0, 1.0, 0.0))).normalized()
        ys = (Rs_rest @ mathutils.Vector((0.0, 1.0, 0.0))).normalized()
        Q_align = yd.rotation_difference(ys).to_matrix()
        # R_target = Rs_pose @ (Rs_rest^-1 @ Q_align @ Rd_rest)
        corr[name] = Rs_rest.inverted() @ Q_align @ Rd_rest
    return corr


def needs_retarget(arm_src, arm_dst) -> bool:
    """Detecta se o FBX importado tem rest pose diferente (T-pose vs A-pose)."""
    bname = "mixamorig:LeftArm"
    if bname not in arm_src.data.bones or bname not in arm_dst.data.bones:
        return False
    yd = (arm_dst.data.bones[bname].matrix_local.to_3x3() @ mathutils.Vector((0.0, 1.0, 0.0))).normalized()
    ys = (arm_src.data.bones[bname].matrix_local.to_3x3() @ mathutils.Vector((0.0, 1.0, 0.0))).normalized()
    return yd.angle(ys) > 0.08  # > ~4.5 graus


def bind_action_slot(arm, act):
    """Vincula Action e ActionSlot corretamente no Blender 5.x."""
    if not arm.animation_data:
        arm.animation_data_create()
    arm.animation_data.action = act
    if hasattr(act, "slots") and act.slots:
        arm.animation_data.action_slot = act.slots[0]


def sample_armature_pose(arm_src, arm_dst, corr):
    """Retorna (dict[bone_name -> armature-space 3x3 target], hips_local_loc)."""
    R_target_map = {}
    for b_dst in arm_dst.data.bones:
        name = b_dst.name
        if name not in corr or name not in arm_src.pose.bones:
            continue
        Rs_pose = arm_src.pose.bones[name].matrix.to_3x3()
        R_target_map[name] = Rs_pose @ corr[name]

    hips_loc = None
    if "mixamorig:Hips" in arm_src.pose.bones:
        hips_loc = arm_src.pose.bones["mixamorig:Hips"].location.copy()
    return R_target_map, hips_loc


def apply_target_rotations_and_keyframe(arm_dst, R_target_map, hips_loc, frame_out: int, hips_base_xz, in_place: bool):
    """Converte matrizes-alvo em rotações locais dos pose bones de arm_dst e grava keyframes."""
    prev_quats = {}
    for b_dst in arm_dst.data.bones:
        name = b_dst.name
        if name not in R_target_map:
            continue
        pb_dst = arm_dst.pose.bones[name]
        Rd_rest = b_dst.matrix_local.to_3x3()
        R_target = R_target_map[name]

        if b_dst.parent and b_dst.parent.name in R_target_map:
            R_parent_pose = R_target_map[b_dst.parent.name]
            R_parent_rest = b_dst.parent.matrix_local.to_3x3()
            R_rel_rest = R_parent_rest.inverted() @ Rd_rest
            R_local = (R_parent_pose @ R_rel_rest).inverted() @ R_target
        else:
            R_local = Rd_rest.inverted() @ R_target

        q = R_local.to_quaternion()
        # Evita flip de sinal de quaternion entre frames consecutivos (double-cover)
        old_q = pb_dst.rotation_quaternion
        if q.dot(old_q) < 0.0:
            q = -q
        pb_dst.rotation_mode = "QUATERNION"
        pb_dst.rotation_quaternion = q
        pb_dst.keyframe_insert(data_path="rotation_quaternion", frame=frame_out)

    if hips_loc is not None and "mixamorig:Hips" in arm_dst.pose.bones:
        pb_hips = arm_dst.pose.bones["mixamorig:Hips"]
        loc = hips_loc.copy()
        if in_place and hips_base_xz is not None:
            loc.x = hips_base_xz[0]
            loc.z = hips_base_xz[1]
        pb_hips.location = loc
        pb_hips.keyframe_insert(data_path="location", frame=frame_out)


def import_temp_fbx(fbx_path: pathlib.Path):
    before_objs = set(bpy.data.objects)
    before_actions = set(bpy.data.actions)
    bpy.ops.import_scene.fbx(filepath=str(fbx_path))
    src_fps = float(bpy.context.scene.render.fps) / float(getattr(bpy.context.scene.render, "fps_base", 1.0) or 1.0)
    if src_fps < 1.0:
        src_fps = 30.0
    new_objs = set(bpy.data.objects) - before_objs
    new_actions = list(set(bpy.data.actions) - before_actions)
    arm_src = next((o for o in new_objs if o.type == "ARMATURE"), None)
    act_src = new_actions[0] if new_actions else None
    return arm_src, act_src, src_fps, new_objs, new_actions


def cleanup_temp(objs, actions):
    for o in objs:
        if o.name in bpy.data.objects:
            bpy.data.objects.remove(o, do_unlink=True)
    for a in actions:
        if a.name in bpy.data.actions:
            bpy.data.actions.remove(a)


def reset_pose(arm):
    for pb in arm.pose.bones:
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)


def bake_single_clip(arm_dst, clip_name: str, fbx_path: pathlib.Path):
    arm_src, act_src, src_fps, new_objs, new_actions = import_temp_fbx(fbx_path)
    if arm_src is None or act_src is None:
        print(f"WARN missing armature/action in {fbx_path.name}")
        cleanup_temp(new_objs, new_actions)
        return None

    bind_action_slot(arm_src, act_src)
    f_start = int(round(act_src.frame_range[0]))
    f_end = int(round(act_src.frame_range[1]))
    step_scale = TARGET_FPS / src_fps
    retarget = needs_retarget(arm_src, arm_dst)
    corr = compute_rest_corrections(arm_src, arm_dst)
    in_place = clip_name in IN_PLACE_CLIPS

    # Criar nova action limpa para arm_dst
    new_act = bpy.data.actions.new(name=clip_name)
    new_act.use_fake_user = True
    reset_pose(arm_dst)
    arm_dst.animation_data.use_nla = False
    arm_dst.animation_data.action = new_act

    scene = bpy.context.scene
    hips_base_xz = None
    # Amostrar em cada frame fonte e gravar no frame normalizado para 60fps
    for f in range(f_start, f_end + 1):
        scene.frame_set(f)
        bpy.context.view_layer.update()
        R_map, hips_loc = sample_armature_pose(arm_src, arm_dst, corr)
        if hips_base_xz is None and hips_loc is not None:
            hips_base_xz = (hips_loc.x, hips_loc.z)
        frame_out = int(round((f - f_start) * step_scale)) + 1
        apply_target_rotations_and_keyframe(arm_dst, R_map, hips_loc, frame_out, hips_base_xz, in_place)

    dur_s = (new_act.frame_range[1] - new_act.frame_range[0]) / TARGET_FPS
    print(f"PACKED {clip_name:16s} src_fps={src_fps:4.0f} retarget={str(retarget):5s} dur={dur_s:.3f}s")

    arm_dst.animation_data.action = None
    cleanup_temp(new_objs, new_actions)
    return new_act


def bake_composite_block_walk(arm_dst, clip_name: str, walk_fbx: pathlib.Path, block_fbx: pathlib.Path):
    """Combina pernas de `walk_fbx` com tronco/braços de `block_fbx` (ambos retargetados)."""
    arm_w, act_w, fps_w, objs_w, acts_w = import_temp_fbx(walk_fbx)
    arm_b, act_b, fps_b, objs_b, acts_b = import_temp_fbx(block_fbx)
    if not (arm_w and act_w and arm_b and act_b):
        print(f"WARN missing composite sources for {clip_name}")
        cleanup_temp(objs_w | objs_b, acts_w + acts_b)
        return None

    bind_action_slot(arm_w, act_w)
    bind_action_slot(arm_b, act_b)
    corr_w = compute_rest_corrections(arm_w, arm_dst)
    corr_b = compute_rest_corrections(arm_b, arm_dst)

    w_start = int(round(act_w.frame_range[0]))
    w_end = int(round(act_w.frame_range[1]))
    b_start = int(round(act_b.frame_range[0]))
    b_end = int(round(act_b.frame_range[1]))
    b_len = max(1, b_end - b_start)
    step_scale = TARGET_FPS / fps_w

    new_act = bpy.data.actions.new(name=clip_name)
    new_act.use_fake_user = True
    reset_pose(arm_dst)
    arm_dst.animation_data.use_nla = False
    arm_dst.animation_data.action = new_act

    scene = bpy.context.scene
    hips_base_xz = None
    for f in range(w_start, w_end + 1):
        # 1) Amostra parte inferior (pernas + Hips) do walk
        scene.frame_set(f)
        bpy.context.view_layer.update()
        R_walk, hips_loc = sample_armature_pose(arm_w, arm_dst, corr_w)
        if hips_base_xz is None and hips_loc is not None:
            hips_base_xz = (hips_loc.x, hips_loc.z)

        # 2) Amostra parte superior (tronco + braços em guarda) do block
        bf = b_start + ((f - w_start) % b_len)
        scene.frame_set(bf)
        bpy.context.view_layer.update()
        R_block, _ = sample_armature_pose(arm_b, arm_dst, corr_b)

        # Combina: pernas do walk + tronco/braços do block (compensando giro de Hips do block -> walk)
        R_merged = {}
        hips_delta = R_walk["mixamorig:Hips"] @ R_block["mixamorig:Hips"].inverted()
        for b in arm_dst.data.bones:
            name = b.name
            if name in LOWER_BODY_BONES:
                if name in R_walk:
                    R_merged[name] = R_walk[name]
            else:
                if name in R_block:
                    R_merged[name] = hips_delta @ R_block[name]

        frame_out = int(round((f - w_start) * step_scale)) + 1
        apply_target_rotations_and_keyframe(arm_dst, R_merged, hips_loc, frame_out, hips_base_xz, True)

    dur_s = (new_act.frame_range[1] - new_act.frame_range[0]) / TARGET_FPS
    print(f"PACKED {clip_name:16s} composite walk+block dur={dur_s:.3f}s")

    arm_dst.animation_data.action = None
    cleanup_temp(objs_w | objs_b, acts_w + acts_b)
    return new_act


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=str(BASE_FBX))

    arm = next((o for o in bpy.data.objects if o.type == "ARMATURE"), None)
    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    if arm is None:
        raise RuntimeError("No armature found in base Mixamo FBX!")

    arm.animation_data_clear()
    for a in list(bpy.data.actions):
        bpy.data.actions.remove(a)

    # Redimensionar imagens embutidas para max 1024px e manter pack
    for img in bpy.data.images:
        if img.size[0] > 1024 or img.size[1] > 1024:
            img.scale(1024, 1024)
            img.pack()

    arm.animation_data_create()
    baked_actions = []

    for clip_name, fbx_path in CLIPS.items():
        if not fbx_path.exists():
            print(f"SKIP missing: {fbx_path}")
            continue
        act = bake_single_clip(arm, clip_name, fbx_path)
        if act:
            baked_actions.append(act)

    for clip_name, (walk_fbx, block_fbx) in COMPOSITE_CLIPS.items():
        if walk_fbx.exists() and block_fbx.exists():
            act = bake_composite_block_walk(arm, clip_name, walk_fbx, block_fbx)
            if act:
                baked_actions.append(act)

    # Empilhar todas as ações como NLA tracks para o exportador glTF
    arm.animation_data.action = None
    arm.animation_data.use_nla = True
    for act in baked_actions:
        track = arm.animation_data.nla_tracks.new()
        track.name = act.name
        start = int(act.frame_range[0])
        strip = track.strips.new(act.name, start, act)
        strip.name = act.name

    # Força FPS 60 na cena
    bpy.context.scene.render.fps = int(TARGET_FPS)
    bpy.context.scene.render.fps_base = 1.0

    # Selecionar armature + meshes para exportação limpa
    bpy.ops.object.select_all(action="DESELECT")
    arm.select_set(True)
    for m in meshes:
        m.select_set(True)
    bpy.context.view_layer.objects.active = arm

    bpy.ops.wm.save_as_mainfile(filepath=str(OUT_BLEND))

    bpy.ops.export_scene.gltf(
        filepath=str(OUT_GLB),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_animations=True,
        export_nla_strips=True,
        export_skins=True,
        export_morph=False,
        export_materials="EXPORT",
        export_image_format="JPEG",
        export_image_quality=85,
        export_optimize_animation_size=True,
    )
    print(f"EXPORTED {len(baked_actions)} clips -> {OUT_GLB}")


if __name__ == "__main__":
    main()
