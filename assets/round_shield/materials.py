"""Materiais Dark-Fantasy Hachurados do Escudo Redondo (frestas/talhos vetoriais em nanquim + PBR estilizado)."""
from matkit import Nodes, rgb, shade


INK_COLOR = rgb(18, 14, 12)


def camera_ink(name="ink", color=INK_COLOR):
    """Contorno de nanquim visível apenas para raios de câmera (não bloqueia luz nem sombra do Cycles)."""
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


def seg_mask_2d(n: Nodes, px, pz, x0, z0, x1, z1, half_w):
    """Distância exata a um segmento 2D (X, Z) em nós do Blender para cortes e frestas sem serrilhado."""
    vx, vz = x1 - x0, z1 - z0
    L2 = vx * vx + vz * vz + 1e-9
    wx = n.math("SUBTRACT", px, x0)
    wz = n.math("SUBTRACT", pz, z0)
    dot = n.math("ADD", n.math("MULTIPLY", wx, vx), n.math("MULTIPLY", wz, vz))
    t_raw = n.math("DIVIDE", dot, L2)
    t_clamped = n.math("MINIMUM", 1.0, n.math("MAXIMUM", 0.0, t_raw))
    cx = n.math("ADD", x0, n.math("MULTIPLY", t_clamped, vx))
    cz = n.math("ADD", z0, n.math("MULTIPLY", t_clamped, vz))
    dx = n.math("SUBTRACT", px, cx)
    dz = n.math("SUBTRACT", pz, cz)
    dist = n.math("SQRT", n.math("ADD", n.math("MULTIPLY", dx, dx), n.math("MULTIPLY", dz, dz)))
    return n.ramp(dist, half_w, half_w * 0.25)


def inked_wood(name, base_rgb):
    n = Nodes(name)
    sep = n.node("ShaderNodeSeparateXYZ", Vector=n.here)
    px, py, pz = sep.outputs["X"], sep.outputs["Y"], sep.outputs["Z"]

    # Veios verticais alongados da madeira de carvalho + variação entre tábuas
    grain_fine = n.noise(0.010, detail=6.0, rough=0.65, stretch=(14.0, 4.0, 0.55))
    grain_broad = n.noise(0.038, detail=4.0, rough=0.55, stretch=(8.0, 3.0, 0.7))
    c = n.mix(n.ramp(grain_broad, 0.32, 0.72), base_rgb, shade(base_rgb, 0.62))
    c = n.mix(n.math("MULTIPLY", n.ramp(grain_fine, 0.66, 0.84), 0.72), c, shade(base_rgb, 0.25))

    # Escurece levemente a face traseira rebaixada (py > 0) como na referência
    back_side = n.ramp(py, -0.002, 0.003)
    c = n.mix(n.math("MULTIPLY", back_side, 0.34), c, shade(base_rgb, 0.35))

    # 6 frestas verticais nítidas (resolução infinita de textura!) entre as 7 tábuas
    ink_acc = n.math("MULTIPLY", px, 0.0)
    for sx in (-0.175, -0.112, -0.048, +0.016, +0.084, +0.156):
        d_seam = n.math("ABSOLUTE", n.math("SUBTRACT", px, sx))
        m_seam = n.ramp(d_seam, 0.0034, 0.0011)
        ink_acc = n.math("MAXIMUM", ink_acc, m_seam)

    # Talhos de batalha frontais (apenas py < 0) nítidos sem degraus de malha!
    front_only = n.ramp(py, 0.001, -0.003)
    cz = 0.290
    front_slashes = [
        (-0.205, cz + 0.145, -0.125, cz + 0.035, 0.0042),
        (-0.200, cz + 0.055, -0.120, cz + 0.155, 0.0038),
        (-0.185, cz - 0.085, -0.085, cz - 0.195, 0.0042),
        (-0.175, cz - 0.180, -0.095, cz - 0.095, 0.0036),
        (+0.065, cz - 0.195, +0.205, cz - 0.045, 0.0042),
        (+0.115, cz - 0.095, +0.170, cz - 0.190, 0.0036),
        (-0.075, cz + 0.135, -0.010, cz + 0.180, 0.0034),
        (+0.140, cz + 0.080, +0.162, cz + 0.102, 0.0115),
        (-0.202, cz - 0.018, -0.188, cz + 0.002, 0.0095),
    ]
    slash_f = n.math("MULTIPLY", px, 0.0)
    for x0, z0, x1, z1, hw in front_slashes:
        slash_f = n.math("MAXIMUM", slash_f, seg_mask_2d(n, px, pz, x0, z0, x1, z1, hw))
    ink_acc = n.math("MAXIMUM", ink_acc, n.math("MULTIPLY", front_only, slash_f))

    # Riscos traseiros (apenas py > 0)
    back_slashes = [
        (-0.045, cz - 0.165, +0.045, cz - 0.085, 0.0036),
        (+0.115, cz + 0.015, +0.185, cz + 0.095, 0.0032),
    ]
    slash_b = n.math("MULTIPLY", px, 0.0)
    for x0, z0, x1, z1, hw in back_slashes:
        slash_b = n.math("MAXIMUM", slash_b, seg_mask_2d(n, px, pz, x0, z0, x1, z1, hw))
    ink_acc = n.math("MAXIMUM", ink_acc, n.math("MULTIPLY", back_side, slash_b))

    # Sombra radial junto ao aro interno e sob a aba da calota
    rad = n.math("SQRT", n.math("ADD", n.math("MULTIPLY", px, px), n.math("MULTIPLY", n.math("SUBTRACT", pz, cz), n.math("SUBTRACT", pz, cz))))
    rim_shadow = n.ramp(rad, 0.228, 0.244)
    boss_shadow = n.math("MULTIPLY", front_only, n.ramp(rad, 0.132, 0.120))
    ink_acc = n.math("MAXIMUM", ink_acc, n.math("MULTIPLY", rim_shadow, 0.80))
    ink_acc = n.math("MAXIMUM", ink_acc, n.math("MULTIPLY", boss_shadow, 0.80))

    c = n.mix(n.math("MULTIPLY", n.edges(), 0.35), c, shade(base_rgb, 1.32))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.75), c, INK_COLOR)
    c = n.mix(ink_acc, c, INK_COLOR)

    bmp = n.bump(n.math("SUBTRACT", grain_fine, n.math("MULTIPLY", ink_acc, 0.85)), 0.0008)
    return n.done(c, 0.74, 0.0, bmp)


def inked_iron(name, base_rgb, rough=0.40, metalness=0.36, wear=0.72):
    n = Nodes(name)
    dirt = n.ramp(n.noise(0.055, detail=5.0), 0.36, 0.72)
    c = n.mix(n.math("MULTIPLY", dirt, 0.44 * wear), base_rgb, shade(base_rgb, 0.46))

    rot_vec = n.node("ShaderNodeMapping", Vector=n.here, Rotation=(0.55, 0.35, 0.65), Scale=(1.0, 1.0, 1.0)).outputs["Vector"]
    wave = n.node("ShaderNodeTexWave", Vector=rot_vec, Scale=230.0, Distortion=1.8, Detail=2.0).outputs["Fac"]
    hatch = n.math("MULTIPLY", n.ramp(wave, 0.72, 0.88), n.math("ADD", n.math("MULTIPLY", n.creases(), 0.78), n.math("MULTIPLY", dirt, 0.34)))
    c = n.mix(hatch, c, INK_COLOR)

    c = n.mix(n.math("MULTIPLY", n.edges(), 0.68 * wear), c, shade(base_rgb, 1.65))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.90), c, INK_COLOR)
    return n.done(c, n.ramp(n.noise(0.03), 0.3, 0.7, rough * 0.82, rough * 1.22), metalness, n.bump(n.noise(0.007, detail=5.0), 0.00025))


def inked_leather(name, base_rgb, rough=0.58):
    n = Nodes(name)
    grain = n.cells(0.004)
    patch = n.ramp(n.noise(0.045), 0.35, 0.72)
    c = n.mix(n.math("MULTIPLY", patch, 0.42), base_rgb, shade(base_rgb, 0.58))
    c = n.mix(n.math("MULTIPLY", n.edges(), 0.45), c, shade(base_rgb, 1.48))
    c = n.mix(n.math("MULTIPLY", n.creases(), 0.88), c, INK_COLOR)
    c = n.mix(n.attribute("ink"), c, INK_COLOR)
    return n.done(c, rough, 0.03, n.bump(grain, 0.0004))


def get(name):
    if name == "wood":
        return inked_wood("wood", rgb(156, 122, 91))
    if name == "iron":
        return inked_iron("iron", rgb(150, 149, 145))
    if name == "handle_leather":
        return inked_leather("handle_leather", rgb(135, 116, 95), rough=0.62)
    if name == "strap_leather":
        return inked_leather("strap_leather", rgb(138, 100, 77), rough=0.56)
    if name == "ink":
        return camera_ink("ink", INK_COLOR)
    return None
