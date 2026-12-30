"""Materiais Dark-Fantasy Hachurados (traço mangá escuro + PBR estilizado p/ iluminação dinâmica do JackSouls)."""
from matkit import Nodes, rgb, shade


INK_COLOR = rgb(18, 15, 14)


def camera_ink(name="ink", color=INK_COLOR):
    """Contorno de nanquim visível apenas para raios de câmera nas faces traseiras (100% transparente p/ luz/sombra)."""
    n = Nodes(name)
    g = n.node("ShaderNodeNewGeometry")
    lp = n.node("ShaderNodeLightPath")
    em = n.node("ShaderNodeEmission", Color=color)
    tr = n.node("ShaderNodeBsdfTransparent")
    # Desenha tinta APENAS quando Is Camera Ray == 1 E Backfacing == 0 (face invertida vista por trás)
    front_hit = n.math("SUBTRACT", 1.0, g.outputs["Backfacing"])
    show_ink = n.math("MULTIPLY", lp.outputs["Is Camera Ray"], front_hit)
    mx = n.node("ShaderNodeMixShader")
    n.t.links.new(show_ink, mx.inputs[0])
    n.t.links.new(tr.outputs[0], mx.inputs[1])
    n.t.links.new(em.outputs[0], mx.inputs[2])
    out = next(q for q in n.t.nodes if q.type == "OUTPUT_MATERIAL")
    n.t.links.new(mx.outputs[0], out.inputs["Surface"])
    n.m["unlit"] = True
    n.m["outline"] = True
    return n.m


def inked_metal(name, base_rgb, rough=0.36, metalness=0.38, wear=0.68, hatch_scale=260.0):
    """Metal estilizado Dark-Fantasy: metallic moderado (0.38) p/ brilhar bem em WebGL sem HDR skybox."""
    n = Nodes(name)
    dirt = n.ramp(n.noise(0.06, detail=5.0), 0.38, 0.72)
    c = n.mix(n.math("MULTIPLY", dirt, 0.42 * wear), base_rgb, shade(base_rgb, 0.48))

    # Hachuras diagonais estilo mangá dark nas áreas côncavas/sombreadas
    rot_vec = n.node("ShaderNodeMapping", Vector=n.here, Rotation=(0.45, 0.0, 0.72), Scale=(1.0, 1.0, 1.0)).outputs["Vector"]
    wave = n.node("ShaderNodeTexWave", Vector=rot_vec, Scale=hatch_scale, Distortion=1.6, Detail=2.0).outputs["Fac"]
    hatch_lines = n.ramp(wave, 0.72, 0.88)
    hatch_mask = n.math("MULTIPLY", hatch_lines, n.math("ADD", n.math("MULTIPLY", n.creases(), 0.75), n.math("MULTIPLY", dirt, 0.32)))
    c = n.mix(hatch_mask, c, INK_COLOR)

    # Quinas claras forjadas + vincos e linhas em nanquim
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.72 * wear), c, shade(base_rgb, 1.65))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.90), c, INK_COLOR)
    c = n.mix(n.math("MULTIPLY", n.attribute("ink"), 0.82), c, INK_COLOR)

    r_out = n.ramp(n.noise(0.035), 0.3, 0.7, rough * 0.82, min(0.82, rough * 1.25))
    bmp = n.bump(n.noise(0.006, detail=5.0), 0.00022 * wear)
    return n.done(c, r_out, metalness, bmp)


def inked_leather(name, base_rgb, rough=0.58):
    n = Nodes(name)
    grain = n.cells(0.0038)
    patch = n.ramp(n.noise(0.045), 0.35, 0.72)
    c = n.mix(n.math("MULTIPLY", patch, 0.42), base_rgb, shade(base_rgb, 0.58))
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.48), c, shade(base_rgb, 1.50))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.88), c, INK_COLOR)
    c = n.mix(n.attribute("ink"), c, INK_COLOR)
    return n.done(c, rough, 0.04, n.bump(grain, 0.0004))


def get(name):
    if name == "steel":
        return inked_metal("steel", rgb(172, 176, 180), rough=0.32, metalness=0.42, wear=0.70, hatch_scale=280.0)
    if name == "iron":
        return inked_metal("iron", rgb(146, 146, 142), rough=0.40, metalness=0.36, wear=0.72, hatch_scale=240.0)
    if name == "leather":
        return inked_leather("leather", rgb(124, 92, 72), rough=0.56)
    if name == "leather_dark":
        return inked_leather("leather_dark", rgb(54, 36, 26), rough=0.66)
    if name == "ink":
        return camera_ink("ink", INK_COLOR)
    return None
