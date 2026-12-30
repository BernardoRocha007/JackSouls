"""Katana (JackSouls) — MeshCrafter3D.
Proporção ajustada conforme pedido:
- Cabo (tsuka + kashira): ~0.30 m
- Lâmina alongada (~1.20x da referência) + habaki: ~0.92 m
- Total: ~1.22 m (ponta em Z=0, base do cabo em Z=1.22, consistente com iron_longsword.glb).
"""
import pathlib
import sys
import numpy as np
from PIL import Image

SKILL = pathlib.Path("/home/dtgi/.gemini/config/skills/meshcrafter3d/scripts")
sys.path.insert(0, str(SKILL))

from meshkit import Mesh, join, loft, outline, rings, save, tube  # noqa: E402


def load_mask():
    im = Image.open(pathlib.Path.cwd() / "refs/front.png").convert("RGBA")
    return np.array(im)[:, :, 3] > 127


def row_bounds(mask, r):
    r = max(0, min(mask.shape[0] - 1, int(round(r))))
    cs = np.where(mask[r])[0]
    if len(cs) == 0:
        return None
    return float(cs[0]), float(cs[-1])


def build_katana_blade(mask, scale_xy, z_guard, blade_len):
    """Lâmina curva (shinogi-zukuri) de gume único (esquerda/externo = corte, direita = dorso)."""
    r_tip, r_guard = 24, 1228
    # Amostra densa de baixo (próximo à guarda) até a ponta (kissaki)
    rows = np.linspace(r_guard, r_tip, 140)
    ring_list = []
    hamon_arr = []
    ink_arr = []

    # Referência da inclinação no habaki para alinhar o eixo no centro do cabo
    b0 = row_bounds(mask, r_guard)
    cx0 = 0.5 * (b0[0] + b0[1])

    for r in rows:
        b = row_bounds(mask, r)
        if not b:
            continue
        u = (r_guard - r) / (r_guard - r_tip)  # 0 na guarda, 1 na ponta
        z = z_guard - u * blade_len
        x_edge = (b[0] - cx0) * scale_xy  # gume afiado (curva externa à esquerda)
        x_spine = (b[1] - cx0) * scale_xy  # dorso grosso (direita)
        w = max(0.002, x_spine - x_edge)
        # Espessura tradicional de katana: ~7.5mm na base, afinando até ~2.5mm na ponta
        t_half = (0.0042 - 0.0022 * (u ** 0.8)) * np.clip((1.0 - u) / 0.06, 0.25, 1.0)
        edge_t = 0.0003

        # Shinogi (crista lateral a 68% do gume para o dorso)
        x_shin = x_edge + 0.68 * w
        x_hamon = x_edge + (0.28 + 0.05 * np.sin(u * 26.0)) * w

        # 8 pontos ao redor da seção shinogi-zukuri
        pts = [
            [x_edge, -edge_t, z],
            [x_hamon, -t_half * 0.62, z],
            [x_shin, -t_half, z],
            [x_spine, -t_half * 0.72, z],
            [x_spine, +t_half * 0.72, z],
            [x_shin, +t_half, z],
            [x_hamon, +t_half * 0.62, z],
            [x_edge, +edge_t, z],
        ]
        ring_list.append(pts)
        # Hamon ondulado marcado nos pontos 1 e 6
        hamon_arr.append([0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0])
        ink_arr.append([0.35, 0.15, 0.55, 0.2, 0.2, 0.55, 0.15, 0.35])

    M = loft(np.array(ring_list, float), caps=True)
    M.a["hamon"] = np.r_[np.array(hamon_arr, np.float32).ravel(), 0.0, 0.0]
    M.a["ink"] = np.r_[np.array(ink_arr, np.float32).ravel(), 0.0, 0.0]
    return M


def build_habaki(z_guard, scale_xy):
    """Colarinho metálico (habaki) logo acima da tsuba."""
    zs = [z_guard + 0.006, z_guard - 0.002, z_guard - 0.036]
    w_list = [0.021, 0.020, 0.0175]
    y_list = [0.0095, 0.009, 0.0072]
    centre = np.c_[np.zeros(len(zs)), np.zeros(len(zs)), zs]
    return loft(rings(centre, w_list, y_list, y_list, square=3.2, n=32))


def build_tsuba(z_guard):
    """Guarda circular (tsuba) da katana com borda chanfrada."""
    # Inclui leve inclinação p/ acompanhar o eixo da tsuka
    n_ang = 48
    ang = np.linspace(0, 2 * np.pi, n_ang, endpoint=False)
    rx, ry = 0.056, 0.050
    layers = [
        (0.18, -0.0045),
        (0.76, -0.0045),
        (0.88, -0.0062),
        (1.00, -0.0042),
        (1.00, +0.0042),
        (0.88, +0.0062),
        (0.76, +0.0045),
        (0.18, +0.0045),
    ]
    P = []
    for rf, dz in layers:
        P.append(np.c_[rx * rf * np.cos(ang), ry * rf * np.sin(ang), np.full(n_ang, z_guard + dz)])
    M = loft(np.array(P, float), caps=True)
    # Marca o canal interno da tsuba com tinta
    rad = np.hypot(M.v[:, 0] / rx, M.v[:, 1] / ry)
    M.a["ink"] = np.clip(1.0 - np.abs(rad - 0.78) / 0.06, 0.0, 0.85).astype(np.float32)
    return M


def build_tsuka(z_guard, handle_len):
    """Cabo tradicional (tsuka) com núcleo claro (samegawa) + 12 faixas cruzadas (ito) + kashira."""
    n_seg = 48
    zs = np.linspace(z_guard + 0.004, z_guard + handle_len - 0.018, n_seg)
    u = np.linspace(0.0, 1.0, n_seg)
    # Leve curvatura natural acompanhando a lâmina
    xs = 0.016 * (u ** 1.35)
    hw = 0.0195 - 0.002 * u
    hy = 0.0135 - 0.0012 * u
    centre = np.c_[xs, np.zeros(n_seg), zs]
    core = loft(rings(centre, hw, hy, hy, square=2.4, n=36))

    # Faixas cruzadas largas (ito) cobrindo ~75% do cabo, deixando pequenos losangos claros (samegawa)
    wraps = []
    turns = 5.5
    for sign in (+1.0, -1.0):
        t = np.linspace(0.0, 1.0, 200)
        zz = z_guard + 0.010 + t * (handle_len - 0.036)
        xx = 0.016 * (t ** 1.35)
        hw_t = 0.0205 - 0.002 * t
        hy_t = 0.0145 - 0.0012 * t
        ang = sign * t * turns * 2.0 * np.pi
        pts = np.c_[xx + hw_t * np.cos(ang), hy_t * np.sin(ang), zz]
        wraps.append(tube(pts, 0.0064, sides=8))
    ito = join(wraps)

    # Kashira (tampa metálica no final do cabo)
    zk0 = z_guard + handle_len - 0.024
    zk1 = z_guard + handle_len
    xk = 0.016
    k_centre = np.array([[xk, 0.0, zk0], [xk, 0.0, zk0 + 0.014], [xk, 0.0, zk1]])
    k_w = [0.019, 0.0195, 0.014]
    k_y = [0.0138, 0.0142, 0.010]
    kashira = loft(rings(k_centre, k_w, k_y, k_y, square=2.6, n=32))
    return core, ito, kashira


def main():
    mask = load_mask()
    # Escala baseada no tamanho do cabo (~0.30m) + lâmina alongada (~0.92m => total 1.22m!)
    scale_xy = 0.00056
    handle_len = 0.30
    blade_len = 0.92
    z_guard = blade_len

    blade = build_katana_blade(mask, scale_xy, z_guard, blade_len)
    habaki = build_habaki(z_guard, scale_xy)
    tsuba = build_tsuba(z_guard)
    samegawa, ito, kashira = build_tsuka(z_guard, handle_len)

    ink_shell = join([
        outline(blade, 0.0009),
        outline(habaki, 0.0009),
        outline(tsuba, 0.0011),
        outline(kashira, 0.0010),
    ])

    save(
        "katana",
        {
            "blade": ("steel", blade),
            "habaki": ("habaki", habaki),
            "tsuba": ("tsuba", tsuba),
            "samegawa": ("samegawa", samegawa),
            "ito_wrap": ("ito", ito),
            "kashira": ("tsuba", kashira),
            "katana_ink": ("ink", ink_shell),
        },
    )


if __name__ == "__main__":
    main()
