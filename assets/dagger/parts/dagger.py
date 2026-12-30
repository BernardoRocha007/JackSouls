"""Adaga (JackSouls) — MeshCrafter3D.
Proporção exata da referência, escalada para o tamanho do antebraço do Hollow:
- Total: 0.34 m (lâmina ~0.205 m, cabo+pomo ~0.135 m).
"""
import pathlib
import sys
import numpy as np
from PIL import Image

SKILL = pathlib.Path("/home/dtgi/.gemini/config/skills/meshcrafter3d/scripts")
sys.path.insert(0, str(SKILL))

from meshkit import curve, join, loft, outline, rings, save, spike, tube  # noqa: E402


def load_mask():
    im = Image.open(pathlib.Path.cwd() / "refs/front.png").convert("RGBA")
    return np.array(im)[:, :, 3] > 127


def row_bounds(mask, r):
    r = max(0, min(mask.shape[0] - 1, int(round(r))))
    cs = np.where(mask[r])[0]
    if len(cs) == 0:
        return None
    return float(cs[0]), float(cs[-1])


def build_blade(mask, scale, z_top_ref):
    """Lâmina larga com ricasso serrilhado (3 dentes/entalhes por lado) e sulco central profundo."""
    r_tip, r_base = 24, 1085
    rows = np.linspace(r_base, r_tip, 140)
    cx = mask.shape[1] * 0.5
    ring_list = []
    ink_arr = []

    for r in rows:
        b = row_bounds(mask, r)
        if not b:
            continue
        u = (r_base - r) / (r_base - r_tip)  # 0 na guarda, 1 na ponta
        z = (r - r_tip) * scale
        hw = max(0.0008, 0.5 * (b[1] - b[0]) * scale)
        hy = max(0.0007, 0.0068 * (1.0 - 0.55 * (u ** 1.3)) * np.clip((1.0 - u) / 0.08, 0.2, 1.0))
        edge_y = min(0.0003, hy * 0.14)
        fuller = 1.0 if u < 0.62 else max(0.0, 1.0 - (u - 0.62) / 0.14)
        groove_y = hy * (1.0 - 0.52 * fuller)

        pts = [
            [+hw, -edge_y, z],
            [+0.34 * hw, -hy, z],
            [+0.14 * hw, -groove_y, z],
            [0.0, -groove_y, z],
            [-0.14 * hw, -groove_y, z],
            [-0.34 * hw, -hy, z],
            [-hw, -edge_y, z],
            [-hw, +edge_y, z],
            [-0.34 * hw, +hy, z],
            [-0.14 * hw, +groove_y, z],
            [0.0, +groove_y, z],
            [+0.14 * hw, +groove_y, z],
            [+0.34 * hw, +hy, z],
            [+hw, +edge_y, z],
        ]
        ring_list.append(pts)
        ink_arr.append([0.2, 0.55, 0.15, 0.55, 0.15, 0.55, 0.2, 0.2, 0.55, 0.15, 0.55, 0.15, 0.55, 0.2])

    M = loft(np.array(ring_list, float), caps=True)
    M.a["ink"] = np.r_[np.array(ink_arr, np.float32).ravel(), 0.0, 0.0]
    return M


def build_guard(scale):
    """Guarda curvada para cima (direção da lâmina) com pontas facetadas e ecusson central."""
    z_mid = (1119 - 24) * scale
    xs = np.linspace(-0.056, +0.056, 45)
    ring_list = []
    prof = [
        (-0.55, +1.0), (-1.0, +0.45), (-1.0, -0.45), (-0.55, -1.0),
        (+0.55, -1.0), (+1.0, -0.45), (+1.0, +0.45), (+0.55, +1.0),
    ]
    for x in xs:
        u = abs(x) / 0.056
        # Curva para a ponta da adaga (-Z em nosso sistema onde ponta=0, cabo=0.34)
        z_curve = z_mid - 0.015 * (u ** 1.65)
        hz = 0.0115 * (1.0 - 0.55 * (u ** 0.7)) + (0.004 if u > 0.90 else 0.0)
        hy = 0.0110 * (1.0 - 0.35 * (u ** 0.8))
        ring_list.append([[x, py * hy, z_curve + pz * hz] for py, pz in prof])
    M = loft(np.array(ring_list, float), caps=True)
    M.a["ink"] = np.clip(1.0 - np.abs(M.v[:, 0]) / 0.0025, 0.0, 0.85).astype(np.float32)
    return M


def build_grip(scale):
    """Cabo curto texturizado em couro escuro com tiras espirais."""
    z0 = (1145 - 24) * scale
    z1 = (1650 - 24) * scale
    zs = np.linspace(z0, z1, 36)
    u = np.linspace(0.0, 1.0, 36)
    # Leve abaulamento central ergonômico
    bulge = 1.0 + 0.14 * np.sin(u * np.pi)
    hw = 0.0132 * bulge
    hy = 0.0102 * bulge
    centre = np.c_[np.zeros(36), np.zeros(36), zs]
    core = loft(rings(centre, hw, hy, hy, square=2.2, n=28))

    t = np.linspace(0.0, 1.0, 160)
    zz = z0 + 0.004 + t * (z1 - z0 - 0.008)
    bt = 1.0 + 0.14 * np.sin(t * np.pi)
    ang = t * 7.5 * 2.0 * np.pi
    pts = np.c_[0.0138 * bt * np.cos(ang), 0.0108 * bt * np.sin(ang), zz]
    wrap = tube(pts, 0.0014, sides=8)
    return core, wrap


def build_ring_pommel(scale):
    """Pomo em anel metálico vazado com 3 espinhos pontudos (esquerda, direita e base)."""
    zc = (1742 - 24) * scale
    r_ring = 0.0165
    ang = np.linspace(0, 2 * np.pi, 40, endpoint=False)
    ring_pts = np.c_[r_ring * np.cos(ang), np.zeros(40), zc + r_ring * np.sin(ang)]
    ring_m = tube(ring_pts, 0.0048, sides=12, closed=True)

    # Colarinho conectando o cabo ao anel
    col_z = [(1642 - 24) * scale, (1672 - 24) * scale]
    collar = loft(rings(np.array([[0, 0, col_z[0]], [0, 0, col_z[1]]]), [0.012, 0.014], [0.009, 0.010], [0.009, 0.010], n=24))

    # 3 espinhos piramidais ao redor do anel
    sp_l = spike((-r_ring, 0.0, zc), (-r_ring - 0.0095, 0.0, zc), 0.009, 0.009, up=(0, 1, 0), sides=4)
    sp_r = spike((+r_ring, 0.0, zc), (+r_ring + 0.0095, 0.0, zc), 0.009, 0.009, up=(0, 1, 0), sides=4)
    sp_b = spike((0.0, 0.0, zc + r_ring), (0.0, 0.0, zc + r_ring + 0.0095), 0.009, 0.009, up=(0, 1, 0), sides=4)
    return join([collar, ring_m, sp_l, sp_r, sp_b])


def main():
    mask = load_mask()
    # Escala exata para 0.34m de comprimento total (tamanho do antebraço do Hollow)
    total_px = 1808.0
    scale = 0.34 / total_px

    blade = build_blade(mask, scale, 0.0)
    guard = build_guard(scale)
    grip_core, grip_wrap = build_grip(scale)
    pommel = build_ring_pommel(scale)

    ink_shell = join([
        outline(blade, 0.0005),
        outline(guard, 0.0006),
        outline(pommel, 0.0005),
    ])

    save(
        "dagger",
        {
            "blade": ("steel", blade),
            "guard": ("iron", guard),
            "grip_core": ("leather", grip_core),
            "grip_wrap": ("leather", grip_wrap),
            "pommel": ("iron", pommel),
            "dagger_ink": ("ink", ink_shell),
        },
    )


if __name__ == "__main__":
    main()
