"""Espadão Curvo (JackSouls) — MeshCrafter3D.
Proporção ajustada conforme pedido do usuário (Hollow = 1.75m):
- Espadão grande (~1.52 m total — um pouco menor que o boneco)
- Lâmina massiva e alongada: ~1.21 m (~80% do total)
- Cabo encurtado e firme: ~0.31 m (~20% do total)
Inclui: pomo facetado em leque, cabo enfaixado com 2 fitas rasgadas, guarda assimétrica em X,
reforço lateral nervurado na base da lâmina e lâmina curva larga com dentes de batalha.
"""
import pathlib
import sys
import numpy as np
from PIL import Image

SKILL = pathlib.Path("/home/dtgi/.gemini/config/skills/meshcrafter3d/scripts")
sys.path.insert(0, str(SKILL))

from meshkit import box, curve, join, loft, outline, rings, save, sweep, tube  # noqa: E402


def load_mask():
    im = Image.open(pathlib.Path.cwd() / "refs/front.png").convert("RGBA")
    return np.array(im)[:, :, 3] > 127


def row_bounds(mask, r):
    r = max(0, min(mask.shape[0] - 1, int(round(r))))
    cs = np.where(mask[r])[0]
    if len(cs) == 0:
        return None
    return float(cs[0]), float(cs[-1])


def build_great_blade(mask, blade_len, width_scale):
    """Lâmina curva larga e pesada (rows 24..1225 -> z = 0..blade_len)."""
    r_tip, r_base = 24, 1225
    rows = np.linspace(r_base, r_tip, 160)
    # Centro alinhado ao punho (col ~264)
    cx_ref = 264.0
    scale_x = width_scale
    ring_list = []
    ink_arr = []

    for r in rows:
        b = row_bounds(mask, r)
        if not b:
            continue
        u = (r_base - r) / (r_base - r_tip)  # 0 na guarda, 1 na ponta
        z = blade_len * (1.0 - u)
        x_left = (b[0] - cx_ref) * scale_x
        x_right = (b[1] - cx_ref) * scale_x
        w = max(0.008, x_right - x_left)
        # Espessura robusta de espadão (~22mm na base, afinando até ~5mm perto da ponta)
        hy = (0.0115 - 0.0070 * (u ** 1.15)) * np.clip((1.0 - u) / 0.05, 0.25, 1.0)
        edge_y = 0.0007

        # Lado esquerdo (+fio principal afiado e curvo), lado direito (dorso chanfrado mais grosso)
        x_bevel_l = x_left + 0.28 * w
        x_spine_r = x_left + 0.80 * w

        pts = [
            [x_left, -edge_y, z],
            [x_bevel_l, -hy, z],
            [x_spine_r, -hy * 0.92, z],
            [x_right, -hy * 0.55, z],
            [x_right, +hy * 0.55, z],
            [x_spine_r, +hy * 0.92, z],
            [x_bevel_l, +hy, z],
            [x_left, +edge_y, z],
        ]
        ring_list.append(pts)
        # Marca a linha do chanfro do fio com nanquim
        ink_arr.append([0.3, 0.72, 0.45, 0.3, 0.3, 0.45, 0.72, 0.3])

    M = loft(np.array(ring_list, float), caps=True)
    M.a["ink"] = np.r_[np.array(ink_arr, np.float32).ravel(), 0.0, 0.0]
    return M


def build_spine_bolster(blade_len, width_scale):
    """Reforço metálico nervurado lateral na base direita da lâmina (detalhe icônico do espadão)."""
    zs = np.linspace(blade_len * 0.68, blade_len + 0.012, 24)
    u = np.linspace(0.0, 1.0, 24)
    xs = 0.056 + 0.014 * u
    hw = 0.018 + 0.006 * np.sin(u * 6.0 * 2.0 * np.pi)
    hy = 0.016 + 0.004 * u
    centre = np.c_[xs, np.zeros(24), zs]
    return loft(rings(centre, hw, hy, hy, square=3.2, n=28))


def build_guard(z_guard):
    """Guarda assimétrica: braço esquerdo caído e direito curvado para cima."""
    xs = np.linspace(-0.118, +0.118, 45)
    ring_list = []
    prof = [
        (-0.6, +1.0), (-1.0, +0.5), (-1.0, -0.5), (-0.6, -1.0),
        (+0.6, -1.0), (+1.0, -0.5), (+1.0, +0.5), (+0.6, +1.0),
    ]
    for x in xs:
        if x < 0:
            u = abs(x) / 0.118
            zc = z_guard + 0.016 * (u ** 1.5)
        else:
            u = x / 0.118
            zc = z_guard - 0.014 * (u ** 1.6)
        hz = 0.016 * (1.0 - 0.35 * u) + (0.006 if u > 0.9 else 0.0)
        hy = 0.017 * (1.0 - 0.25 * u)
        ring_list.append([[x, py * hy, zc + pz * hz] for py, pz in prof])
    return loft(np.array(ring_list, float), caps=True)


def build_handle_and_ribbons(z_guard, handle_len):
    """Cabo compacto (~0.31m) enfaixado, tiras em X na guarda e 2 pontas rasgadas penduradas."""
    z_p0 = z_guard + handle_len - 0.068
    zs = np.linspace(z_guard + 0.004, z_p0 + 0.010, 36)
    hw = np.linspace(0.024, 0.020, 36)
    hy = np.linspace(0.018, 0.0155, 36)
    centre = np.c_[np.zeros(36), np.zeros(36), zs]
    core = loft(rings(centre, hw, hy, hy, square=2.3, n=32))

    t = np.linspace(0.0, 1.0, 160)
    zz = z_guard + 0.008 + t * (z_p0 - z_guard - 0.006)
    ang = t * 6.5 * 2.0 * np.pi
    pts = np.c_[(0.0245 - 0.004 * t) * np.cos(ang), (0.0185 - 0.003 * t) * np.sin(ang), zz]
    wrap = tube(pts, 0.0024, sides=8)

    # 2 fitas rasgadas saindo da base do cabo (próximo ao pomo)
    prof_rib = np.array([[-0.009, -0.0018], [+0.009, -0.0018], [+0.009, +0.0018], [-0.009, +0.0018]])
    r1 = curve([[-0.018, -0.004, z_p0 - 0.052], [-0.042, -0.008, z_p0 - 0.015], [-0.066, -0.012, z_p0 + 0.022]], 22)
    r2 = curve([[+0.018, +0.004, z_p0 - 0.050], [+0.044, +0.006, z_p0 - 0.012], [+0.060, +0.010, z_p0 + 0.028]], 22)
    sc = np.linspace(1.0, 0.25, 22)
    ribbons = join([sweep(r1, (0, 1, 0), prof_rib, scale=sc), sweep(r2, (0, 1, 0), prof_rib, scale=sc)])

    # Pomo facetado em leque/coroa (octogonal)
    zp = np.array([z_p0, z_p0 + 0.020, z_p0 + 0.048, z_p0 + 0.068])
    wp = [0.021, 0.036, 0.044, 0.024]
    yp = [0.016, 0.027, 0.033, 0.018]
    pommel = loft(rings(np.c_[np.zeros(4), np.zeros(4), zp], wp, yp, yp, n=16))
    return core, wrap, ribbons, pommel


def main():
    mask = load_mask()
    # Proporção de espadão real (Hollow = 1.75m): total = 1.52m (lâmina 1.21m + cabo 0.31m!)
    blade_len = 1.21
    handle_len = 0.31
    width_scale = 0.00072

    blade = build_great_blade(mask, blade_len, width_scale)
    bolster = build_spine_bolster(blade_len, width_scale)
    guard = build_guard(blade_len)
    grip_core, grip_wrap, ribbons, pommel = build_handle_and_ribbons(blade_len, handle_len)

    ink_shell = join([
        outline(blade, 0.0014),
        outline(bolster, 0.0012),
        outline(guard, 0.0013),
        outline(pommel, 0.0012),
    ])

    save(
        "greatsword",
        {
            "blade": ("steel", blade),
            "spine_bolster": ("iron", bolster),
            "guard": ("iron", guard),
            "grip_core": ("leather", grip_core),
            "grip_wrap": ("leather", grip_wrap),
            "ribbons": ("ribbon", ribbons),
            "pommel": ("iron", pommel),
            "greatsword_ink": ("ink", ink_shell),
        },
    )


if __name__ == "__main__":
    main()
