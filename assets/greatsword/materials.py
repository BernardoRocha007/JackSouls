"""Materiais Dark-Fantasy Hachurados do Espadão (aço gasto com crateras + couro/faixa escura)."""
from matkit import Nodes, rgb, shade


INK_COLOR = rgb(16, 13, 12)


def camera_ink(name="ink", color=INK_COLOR):
    n = Nodes(name)
    g = n.node("ShaderNodeNewGeometry")
    lp = n.node("ShaderNodeLightPath")
    em = n.node("ShaderNodeEmission", Color=color)
    tr = n.node("ShaderNodeBsdfTransparent")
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


def inked_metal(name, base_rgb, rough=0.40, metalness=0.38, wear=0.78):
    n = Nodes(name)
    dirt = n.ramp(n.noise(0.08, detail=6.0), 0.34, 0.72)
    c = n.mix(n.math("MULTIPLY", dirt, 0.48 * wear), base_rgb, shade(base_rgb, 0.44))
    rot_vec = n.node("ShaderNodeMapping", Vector=n.here, Rotation=(0.50, 0.15, 0.78), Scale=(1.0, 1.0, 1.0)).outputs["Vector"]
    wave = n.node("ShaderNodeTexWave", Vector=rot_vec, Scale=190.0, Distortion=2.2, Detail=2.0).outputs["Fac"]
    hatch = n.math("MULTIPLY", n.ramp(wave, 0.71, 0.88), n.math("ADD", n.math("MULTIPLY", n.creases(), 0.82), n.math("MULTIPLY", dirt, 0.36)))
    c = n.mix(hatch, c, INK_COLOR)
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.74 * wear), c, shade(base_rgb, 1.68))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.90), c, INK_COLOR)
    c = n.mix(n.math("MULTIPLY", n.attribute("ink"), 0.88), c, INK_COLOR)
    return n.done(c, rough, metalness, n.bump(n.noise(0.008, detail=5.0), 0.00035 * wear))


def inked_cloth(name, base_rgb, rough=0.78):
    n = Nodes(name)
    patch = n.ramp(n.noise(0.045), 0.35, 0.72)
    c = n.mix(n.math("MULTIPLY", patch, 0.42), base_rgb, shade(base_rgb, 0.56))
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.45), c, shade(base_rgb, 1.48))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.90), c, INK_COLOR)
    c = n.mix(n.attribute("ink"), c, INK_COLOR)
    return n.done(c, rough, 0.02, n.bump(n.cells(0.0032), 0.00038))


def get(name):
    if name == "steel":
        return inked_metal("steel", rgb(154, 156, 158), rough=0.38, metalness=0.40, wear=0.82)
    if name == "iron":
        return inked_metal("iron", rgb(120, 120, 120), rough=0.46, metalness=0.34, wear=0.85)
    if name == "leather":
        return inked_cloth("leather", rgb(64, 58, 52), rough=0.74)
    if name == "ribbon":
        return inked_cloth("ribbon", rgb(76, 68, 60), rough=0.82)
    if name == "ink":
        return camera_ink("ink", INK_COLOR)
    return None
