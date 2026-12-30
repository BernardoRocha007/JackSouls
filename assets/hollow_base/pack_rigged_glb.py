"""Empacota o personagem riggado do Mixamo + 23 animações (Sword&Shield + GreatSword + Roll)
em um único `/home/dtgi/Projetos/JackSouls/apps/web/public/models/hollow_rigged.glb`.
Trava root motion horizontal (X/Y no Blender) do osso Hips para sincronizar com o rapier3d.
"""
import pathlib
import bpy

ROOT = pathlib.Path("/home/dtgi/Projetos/JackSouls/assets/hollow_base")
SS = ROOT / "anims/sword_shield"
GS = ROOT / "anims/great_sword"
ROLLS = ROOT / "anims/rolls"
OUT_GLB = pathlib.Path("/home/dtgi/Projetos/JackSouls/apps/web/public/models/hollow_rigged.glb")
OUT_BLEND = ROOT / "output/hollow_rigged.blend"

BASE_FBX = SS / "hollow_base_for_mixamo.fbx"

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
    # Compartilhado
    "Roll":            ROLLS / "Sprinting Forward Roll.fbx",
}

IN_PLACE_CLIPS = {"ss_Move", "gs_Move", "Roll", "ss_AttackLight", "ss_AttackLight2", "ss_AttackHeavy", "gs_AttackLight", "gs_AttackLight2", "gs_AttackHeavy"}

TARGET_FPS = 60.0


def get_action_fcurves(action):
    """Compatibilidade Blender 4.x / 5.x (channelbags/layers)."""
    if hasattr(action, "fcurves") and action.fcurves:
        return list(action.fcurves)
    fcurves = []
    if hasattr(action, "layers"):
        for layer in action.layers:
            for strip in getattr(layer, "strips", []):
                for cb in getattr(strip, "channelbags", []):
                    fcurves.extend(list(cb.fcurves))
    return fcurves


def rescale_action_time(action, time_scale: float):
    """Reescala os keyframes no tempo para compensar FBX 30fps vs 60fps."""
    if abs(time_scale - 1.0) < 1e-4:
        return
    for fc in get_action_fcurves(action):
        for kp in fc.keyframe_points:
            kp.co[0] = (kp.co[0] - 1.0) * time_scale + 1.0
            kp.handle_left[0] = (kp.handle_left[0] - 1.0) * time_scale + 1.0
            kp.handle_right[0] = (kp.handle_right[0] - 1.0) * time_scale + 1.0
        fc.update()


def strip_hips_xz(action):
    """Remove deslocamento horizontal do osso Hips (mantendo altura vertical) para jogo In-Place."""
    for fc in get_action_fcurves(action):
        dp = fc.data_path
        if "Hips" in dp and dp.endswith(".location") and fc.array_index in (0, 2):
            if not fc.keyframe_points:
                continue
            base_val = fc.keyframe_points[0].co[1]
            for kp in fc.keyframe_points:
                kp.co[1] = base_val
                kp.handle_left[1] = base_val
                kp.handle_right[1] = base_val
            fc.update()


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=str(BASE_FBX))

    arm = next((o for o in bpy.data.objects if o.type == "ARMATURE"), None)
    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    if arm is None:
        raise RuntimeError("No armature found in base Mixamo FBX!")

    # Limpar action inicial da T-pose
    arm.animation_data_clear()
    for a in list(bpy.data.actions):
        bpy.data.actions.remove(a)

    # Redimensionar imagens embutidas para max 1024px e manter pack
    for img in bpy.data.images:
        if img.size[0] > 1024 or img.size[1] > 1024:
            img.scale(1024, 1024)
            img.pack()

    # Verificar nomes dos ossos de mão
    hand_bones = [b.name for b in arm.data.bones if "Hand" in b.name]
    print(f"ARMATURE: {arm.name}, bones={len(arm.data.bones)}, hand_bones={hand_bones[:6]}")

    # Garantir animation_data e NLA tracks
    arm.animation_data_create()
    imported_names = []

    for clip_name, fbx_path in CLIPS.items():
        if not fbx_path.exists():
            print(f"SKIP missing: {fbx_path}")
            continue
        before_objs = set(bpy.data.objects)
        before_actions = set(bpy.data.actions)

        bpy.ops.import_scene.fbx(filepath=str(fbx_path))
        src_fps = float(bpy.context.scene.render.fps) / float(getattr(bpy.context.scene.render, "fps_base", 1.0) or 1.0)
        if src_fps < 1.0:
            src_fps = 30.0
        time_scale = TARGET_FPS / src_fps

        new_objs = set(bpy.data.objects) - before_objs
        new_actions = list(set(bpy.data.actions) - before_actions)
        if not new_actions:
            print(f"WARN no action in {fbx_path.name}")
        else:
            act = new_actions[0]
            act.name = clip_name
            act.use_fake_user = True
            rescale_action_time(act, time_scale)
            if clip_name in IN_PLACE_CLIPS:
                strip_hips_xz(act)

            track = arm.animation_data.nla_tracks.new()
            track.name = clip_name
            start = int(act.frame_range[0])
            strip = track.strips.new(clip_name, start, act)
            strip.name = clip_name
            dur_s = (act.frame_range[1] - act.frame_range[0]) / TARGET_FPS
            print(f"PACKED {clip_name:16s} src_fps={src_fps:4.0f} scale={time_scale:.2f} dur={dur_s:.3f}s")
            imported_names.append(clip_name)

        # Remove objetos temporários do import (armature/mesh extra)
        for o in new_objs:
            bpy.data.objects.remove(o, do_unlink=True)

    # Força FPS de exportação em 60 para todas as ações já normalizadas
    bpy.context.scene.render.fps = int(TARGET_FPS)
    bpy.context.scene.render.fps_base = 1.0

    # Remover ações extras órfãs
    for a in list(bpy.data.actions):
        if a.name not in imported_names:
            bpy.data.actions.remove(a)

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
    print(f"EXPORTED {len(imported_names)} clips -> {OUT_GLB}")


if __name__ == "__main__":
    main()
