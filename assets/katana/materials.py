"""Materiais Dark-Fantasy Hachurados da Katana."""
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


def inked_steel(name, base_rgb, rough=0.24, metalness=0.52):
    n = Nodes(name)
    dirt = n.ramp(n.noise(0.05, detail=4.0), 0.40, 0.75)
    c = n.mix(n.math("MULTIPLY", dirt, 0.30), base_rgb, shade(base_rgb, 0.55))
    # Linha hamon ondulada gravada via atributo 'hamon'
    c = n.mix(n.math("MULTIPLY", n.attribute("hamon"), 0.85), c, shade(base_rgb, 1.48))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.82), c, INK_COLOR)
    c = n.mix(n.math("MULTIPLY", n.attribute("ink"), 0.80), c, INK_COLOR)
    return n.done(c, rough, metalness, n.bump(n.noise(0.005, detail=4.0), 0.00014))


def inked_iron(name, base_rgb, rough=0.42, metalness=0.40):
    n = Nodes(name)
    dirt = n.ramp(n.noise(0.04, detail=5.0), 0.35, 0.70)
    c = n.mix(n.math("MULTIPLY", dirt, 0.45), base_rgb, shade(base_rgb, 0.42))
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.65), c, shade(base_rgb, 1.70))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.90), c, INK_COLOR)
    c = n.mix(n.attribute("ink"), c, INK_COLOR)
    return n.done(c, rough, metalness, n.bump(n.noise(0.006, detail=4.0), 0.00022))


def inked_wrap(name, base_rgb, rough=0.72):
    n = Nodes(name)
    patch = n.ramp(n.noise(0.03), 0.35, 0.72)
    c = n.mix(n.math("MULTIPLY", patch, 0.38), base_rgb, shade(base_rgb, 0.55))
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.42), c, shade(base_rgb, 1.45))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.92), c, INK_COLOR)
    c = n.mix(n.attribute("ink"), c, INK_COLOR)
    return n.done(c, rough, 0.02, n.bump(n.cells(0.0028), 0.00035))


def get(name):
    if name == "steel":
        return inked_steel("steel", rgb(178, 182, 186), rough=0.22, metalness=0.52)
    if name == "habaki":
        return inked_iron("habaki", rgb(156, 154, 148), rough=0.34, metalness=0.45)
    if name == "tsuba":
        return inked_iron("tsuba", rgb(76, 76, 78), rough=0.44, metalness=0.42)
    if name == "ito":
        return inked_wrap("ito", rgb(34, 34, 38), rough=0.74)
    if name == "samegawa":
        return inked_wrap("samegawa", rgb(196, 190, 176), rough=0.62)
    if name == "ink":
        return camera_ink("ink", INK_COLOR)
    return None
