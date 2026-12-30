"""Materiais Dark-Fantasy Hachurados da Adaga."""
from matkit import Nodes, rgb, shade


INK_COLOR = rgb(16, 14, 14)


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


def inked_metal(name, base_rgb, rough=0.30, metalness=0.45, wear=0.65):
    n = Nodes(name)
    dirt = n.ramp(n.noise(0.03, detail=5.0), 0.38, 0.72)
    c = n.mix(n.math("MULTIPLY", dirt, 0.42 * wear), base_rgb, shade(base_rgb, 0.48))
    rot_vec = n.node("ShaderNodeMapping", Vector=n.here, Rotation=(0.45, 0.0, 0.72), Scale=(1.0, 1.0, 1.0)).outputs["Vector"]
    wave = n.node("ShaderNodeTexWave", Vector=rot_vec, Scale=360.0, Distortion=1.4, Detail=2.0).outputs["Fac"]
    hatch = n.math("MULTIPLY", n.ramp(wave, 0.72, 0.88), n.math("ADD", n.math("MULTIPLY", n.creases(), 0.75), n.math("MULTIPLY", dirt, 0.32)))
    c = n.mix(hatch, c, INK_COLOR)
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.72 * wear), c, shade(base_rgb, 1.65))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.90), c, INK_COLOR)
    c = n.mix(n.math("MULTIPLY", n.attribute("ink"), 0.80), c, INK_COLOR)
    return n.done(c, rough, metalness, n.bump(n.noise(0.004, detail=4.0), 0.00018))


def inked_leather(name, base_rgb, rough=0.64):
    n = Nodes(name)
    patch = n.ramp(n.noise(0.025), 0.35, 0.72)
    c = n.mix(n.math("MULTIPLY", patch, 0.40), base_rgb, shade(base_rgb, 0.52))
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.46), c, shade(base_rgb, 1.50))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.90), c, INK_COLOR)
    c = n.mix(n.attribute("ink"), c, INK_COLOR)
    return n.done(c, rough, 0.02, n.bump(n.cells(0.0025), 0.0003))


def get(name):
    if name == "steel":
        return inked_metal("steel", rgb(174, 178, 182), rough=0.28, metalness=0.46, wear=0.65)
    if name == "iron":
        return inked_metal("iron", rgb(138, 140, 142), rough=0.38, metalness=0.40, wear=0.70)
    if name == "leather":
        return inked_leather("leather", rgb(44, 42, 42), rough=0.66)
    if name == "ink":
        return camera_ink("ink", INK_COLOR)
    return None
