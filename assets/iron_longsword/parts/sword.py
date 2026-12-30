"""Espada Longa de Ferro (JackSouls) — MeshCrafter3D Stage 1 (Grey Form + Full Hard-Surface Detail).
Constrói:
- Pomo em disco chanfrado (wheel pommel) com medalhão rebaixado e pino superior (peen)
- Empunhadura oval encapada com 7 voltas helicoidais de tira de couro
- Guarda curvada (quillons) com seção hexagonal e bico central (ecusson) sobre o sulco
- Lâmina de dois gumes com sulco central (fuller), crista de ponta e os 5 dentes de batalha exatos da referência
"""
import pathlib
import sys
import numpy as np

SKILL = pathlib.Path("/home/dtgi/.gemini/config/skills/meshcrafter3d/scripts")
sys.path.insert(0, str(SKILL))

from meshkit import Mesh, grid_faces, join, loft, outline, rings, save, tube, curve  # noqa: E402
import project  # noqa: E402


def mask_bounds_row(mask, r, col_min=0, col_max=None):
    h, w = mask.shape
    r_clamped = max(0, min(h - 1, int(round(r))))
    c1 = w if col_max is None else min(w, col_max)
    sub = np.where(mask[r_clamped, col_min:c1])[0]
    if len(sub) == 0:
        return None
    return float(col_min + sub[0]), float(col_min + sub[-1])


def build_peen(F, S, mf, ms):
    """Pino rebitado no topo do pomo (rows 20..33, mergulhando até row 40 dentro do pomo)."""
    rows = [40, 32, 28, 24, 21]
    z_list, x_c, hw_list, hy_list = [], [], [], []
    for r in rows:
        bf = mask_bounds_row(mf, r) if r >= 21 else mask_bounds_row(mf, 22)
        bs = mask_bounds_row(ms, max(28, r))
        if not bf or not bs:
            continue
        pL, pR = F.at(bf[0], r), F.at(bf[1], r)
        sF, sB = S.at(bs[0], r), S.at(bs[1], r)
        scale = 0.55 if r == 21 else (0.85 if r == 40 else 1.0)
        z_list.append(pL[2])
        x_c.append(0.5 * (pL[0] + pR[0]))
        hw_list.append(max(0.004, 0.5 * abs(pR[0] - pL[0]) * scale))
        hy_list.append(max(0.004, 0.5 * abs(sB[1] - sF[1]) * 0.62 * scale))
    centre = np.c_[x_c, np.zeros(len(z_list)), z_list]
    return loft(rings(centre, hw_list, hy_list, hy_list, n=32))


def build_pommel(F, S, mf, ms):
    """Pomo em roda chanfrada (wheel pommel): disco circular na frente (rows 30..136)
    com chanfro lateral e medalhão central levemente rebaixado nas duas faces.
    """
    center_row = 83.0
    p_center = F.at(195.5, center_row)
    cx, cz = float(p_center[0]), float(p_center[2])

    # Mede o raio polar real da máscara frontal ao redor de (cx, cz)
    n_ang = 64
    angles = np.linspace(0, 2 * np.pi, n_ang, endpoint=False)
    radii = np.zeros(n_ang)
    for ia, ang in enumerate(angles):
        dx, dz = np.cos(ang), np.sin(ang)
        best_r = 0.042
        for dist in np.linspace(0.020, 0.055, 70):
            px, pz = cx + dx * dist, cz + dz * dist
            col, row = F.pixel([px, 0.0, pz])
            ri, ci = int(round(row)), int(round(col))
            if 0 <= ri < mf.shape[0] and 0 <= ci < mf.shape[1]:
                # Acima de row 31 é o peen, abaixo de row 136 é o grip
                if 30 <= ri <= 137 and mf[ri, ci]:
                    best_r = dist
        radii[ia] = best_r
    # Suavização leve circular preservando a silhueta exata
    radii = 0.2 * np.roll(radii, -1) + 0.6 * radii + 0.2 * np.roll(radii, 1)

    # Espessura máxima Y lida da máscara lateral no centro do pomo (rows 65..100)
    bs_mid = mask_bounds_row(ms, 83)
    sF, sB = S.at(bs_mid[0], 83), S.at(bs_mid[1], 83)
    y_mid = 0.5 * (sF[1] + sB[1])
    max_hy = 0.5 * abs(sB[1] - sF[1])  # ~0.0262 m

    # Perfil radial do wheel pommel (do centro na frente -> borda -> centro atrás):
    # r_frac, side_sign (-1 frente, +1 costas), hy_frac
    profile_front = [
        (0.04, 0.86),  # centro do medalhão rebaixado
        (0.46, 0.86),  # borda do medalhão interno
        (0.51, 1.00),  # anel elevado plano
        (0.66, 1.00),  # quina externa do plano
        (0.94, 0.42),  # chanfro 45 graus até a borda
        (1.00, 0.14),  # quina da borda cilíndrica
    ]
    ring_layers = []
    # Face frontal (-Y) do centro até a borda
    for rf, yf in profile_front:
        r_ang = radii * rf
        xs = cx + r_ang * np.cos(angles)
        zs = cz + r_ang * np.sin(angles)
        ys = np.full(n_ang, y_mid - max_hy * yf)
        ring_layers.append(np.c_[xs, ys, zs])
    # Face traseira (+Y) da borda voltando ao centro
    for rf, yf in reversed(profile_front):
        r_ang = radii * rf
        xs = cx + r_ang * np.cos(angles)
        zs = cz + r_ang * np.sin(angles)
        ys = np.full(n_ang, y_mid + max_hy * yf)
        ring_layers.append(np.c_[xs, ys, zs])

    M = loft(np.array(ring_layers, float), caps=True)
    # Marca o anel do medalhão interno (r ~ 0.48 R) e micro-trincas com atributo de tinta
    rad_v = np.hypot(M.v[:, 0] - cx, M.v[:, 2] - cz)
    r_ref = np.mean(radii)
    ring_ink = np.clip(1.0 - np.abs(rad_v - 0.485 * r_ref) / 0.0022, 0.0, 1.0)
    M.a["ink"] = ring_ink.astype(np.float32)
    return M


def build_grip_and_wraps(F, S, mf, ms):
    """Cabo de couro (rows 128..370) + 7 tiras espirais em relevo."""
    sample_rows = np.linspace(372, 128, 55)  # de baixo (dentro da guarda) até dentro do pomo
    z_list, xc_list, yc_list, hw_list, hy_list = [], [], [], [], []
    for r in sample_rows:
        rc = min(365, max(136, r))
        bf = mask_bounds_row(mf, rc)
        bs = mask_bounds_row(ms, rc)
        if not bf or not bs:
            continue
        pL, pR = F.at(bf[0], r), F.at(bf[1], r)
        sF, sB = S.at(bs[0], r), S.at(bs[1], r)
        z_list.append(pL[2])
        xc_list.append(0.5 * (pL[0] + pR[0]))
        yc_list.append(0.5 * (sF[1] + sB[1]))
        # Recua 0.7mm no núcleo para que as voltas de couro fiquem no contorno exato
        hw_list.append(max(0.008, 0.5 * abs(pR[0] - pL[0]) - 0.0007))
        hy_list.append(max(0.008, 0.5 * abs(sB[1] - sF[1]) - 0.0007))

    centre = np.c_[xc_list, yc_list, z_list]
    core = loft(rings(centre, hw_list, hy_list, hy_list, square=2.2, n=40))

    # Cordões/costuras helicoidais entre as 7 faixas de couro (relevo sutil de 1.1 mm)
    z0, z1 = z_list[2], z_list[-3]
    turns = 7.2
    t = np.linspace(0.0, 1.0, 220)
    zz = z0 + (z1 - z0) * t
    hw_t = np.interp(zz, z_list, hw_list) + 0.0004
    hy_t = np.interp(zz, z_list, hy_list) + 0.0004
    xc_t = np.interp(zz, z_list, xc_list)
    yc_t = np.interp(zz, z_list, yc_list)
    ang = t * turns * 2.0 * np.pi
    helix_pts = np.c_[xc_t + hw_t * np.cos(ang), yc_t + hy_t * np.sin(ang), zz]
    wrap_cord = tube(helix_pts, 0.0014, sides=8)
    return core, wrap_cord


def build_crossguard(F, S, mf, ms):
    """Guarda curvada para baixo com seção hexagonal chanfrada e bico central (ecusson)."""
    # Varre da ponta esquerda (col 20) até a ponta direita (col 371) lendo topo e base da guarda
    cols = np.linspace(21, 370, 81)
    xs, z_top, z_bot = [], [], []
    for c in cols:
        ci = int(round(c))
        # Na faixa central (cols 144..247), a lâmina desce abaixo da guarda; o bico central (ecusson)
        # vai até row ~426 no centro (col 196) e sobe linearmente para row ~405 nas bordas da lâmina!
        ys_mask = np.where(mf[363:434, ci])[0]
        if len(ys_mask) == 0:
            continue
        r_top = 363 + float(ys_mask[0])
        if 143 <= ci <= 248:
            # Bico central em V suave (ecusson) do quillon (row 405) até a ponta do bico (row 427 em col 196)
            dist_mid = abs(ci - 195.5) / 52.5
            r_top = 364.5 + 3.0 * dist_mid
            r_bot = 427.0 - 22.0 * (dist_mid ** 0.85)
        else:
            r_bot = 363 + float(ys_mask[-1])

        pT = F.at(c, r_top)
        pB = F.at(c, r_bot)
        xs.append(pT[0])
        z_top.append(pT[2])
        z_bot.append(pB[2])

    xs = np.array(xs)
    z_top = np.array(z_top)
    z_bot = np.array(z_bot)

    # Suavização leve preservando o pico central
    bs = mask_bounds_row(ms, 396)
    sF, sB = S.at(bs[0], 396), S.at(bs[1], 396)
    y_mid = 0.5 * (sF[1] + sB[1])
    max_hy = 0.5 * abs(sB[1] - sF[1])  # ~0.0278 m no centro, afinando até as pontas

    # Constrói anéis de seção chanfrada fiel à vista lateral (topo/base planos + faceta vertical central)
    ring_list = []
    max_x = max(abs(xs[0]), abs(xs[-1]))
    oct_prof = [
        (-0.52, +1.00),
        (-1.00, +0.58),
        (-1.00, -0.58),
        (-0.52, -1.00),
        (+0.52, -1.00),
        (+1.00, -0.58),
        (+1.00, +0.58),
        (+0.52, +1.00),
    ]
    for i, x in enumerate(xs):
        u = abs(x) / max_x  # 0 no centro, 1 nas pontas
        tip_taper = np.clip((1.0 - u) / 0.035, 0.42, 1.0)
        hy = max_hy * (1.0 - 0.40 * (u ** 0.75)) * tip_taper
        zc = 0.5 * (z_top[i] + z_bot[i])
        hz = max(0.002, 0.5 * (z_top[i] - z_bot[i]) * tip_taper)
        ring = [[x, y_mid + py * hy, zc + pz * hz] for py, pz in oct_prof]
        ring_list.append(ring)

    M = loft(np.array(ring_list, float), caps=True)
    # Marca o vinco vertical central do bico da guarda (ecusson) em x ~ 0
    M.a["ink"] = np.clip(1.0 - np.abs(M.v[:, 0]) / 0.0028, 0.0, 0.90).astype(np.float32)
    return M


def build_blade(F, S, mf, ms):
    """Lâmina de dois gumes (rows 412..1326) lendo cada dente de batalha da máscara frontal,
    com sulco central (fuller) perfeitamente reto/forjado até row 1050 e ponta em crista diamante.
    """
    rows = list(range(1326, 428, -2)) + [424, 416, 408]
    ring_list = []

    # Centro da lâmina reto da base à ponta para que o fuller não ondule nos dentes das bordas
    p_base_c = F.at(195.5, 440)
    p_tip_c = F.at(196.0, 1326)

    for r in rows:
        rc_f = max(434, min(1326, r))
        rc_s = max(434, min(1326, r))
        bf = mask_bounds_row(mf, rc_f, col_min=135, col_max=260)
        bs = mask_bounds_row(ms, rc_s)
        if not bf or not bs:
            continue
        pL, pR = F.at(bf[0], r), F.at(bf[1], r)
        sF, sB = S.at(bs[0], r), S.at(bs[1], r)
        z = float(pL[2])
        xL, xR = float(pL[0]), float(pR[0])
        x_neg, x_pos = min(xL, xR), max(xL, xR)

        # Eixo central e largura suave (sem dentes) para guiar o sulco central reto
        u_blade = np.clip((r - 434.0) / (1326.0 - 434.0), 0.0, 1.0)
        xc_straight = float(p_base_c[0] * (1.0 - u_blade) + p_tip_c[0] * u_blade)
        smooth_hw = max(0.001, 0.041 * (1.0 - 0.34 * u_blade) * np.clip((1.0 - u_blade) / 0.14, 0.02, 1.0))

        yc = 0.5 * (sF[1] + sB[1])
        hy_side = max(0.0007, 0.5 * abs(sB[1] - sF[1]))

        if r < 1015:
            fuller = 1.0
        elif r < 1095:
            fuller = 1.0 - (r - 1015) / 80.0
        else:
            fuller = 0.0

        ridge_off = min(0.38 * smooth_hw, 0.65 * min(max(0.0005, xc_straight - x_neg), max(0.0005, x_pos - xc_straight)))
        groove_off = 0.46 * ridge_off
        edge_y = min(0.0006, hy_side * 0.11)
        groove_y = hy_side * (1.0 - 0.46 * fuller)

        pts_xy = [
            (x_pos, yc - edge_y),
            (xc_straight + ridge_off, yc - hy_side),
            (xc_straight + groove_off, yc - groove_y),
            (xc_straight, yc - groove_y),
            (xc_straight - groove_off, yc - groove_y),
            (xc_straight - ridge_off, yc - hy_side),
            (x_neg, yc - edge_y),
            (x_neg, yc + edge_y),
            (xc_straight - ridge_off, yc + hy_side),
            (xc_straight - groove_off, yc + groove_y),
            (xc_straight, yc + groove_y),
            (xc_straight + groove_off, yc + groove_y),
            (xc_straight + ridge_off, yc + hy_side),
            (x_pos, yc + edge_y),
        ]
        ring_list.append([[px, py, z] for px, py in pts_xy])

    M = loft(np.array(ring_list, float), caps=True)
    # Linhas de nanquim sutis na crista central e bordas do fuller (os dentes já escurecem via Pointiness)
    n_rings = len(ring_list)
    ink_arr = np.zeros((n_rings, 14), np.float32)
    for idx in (1, 3, 5, 8, 10, 12):
        ink_arr[:, idx] = 0.42
    M.a["ink"] = np.r_[ink_arr.ravel(), 0.0, 0.0].astype(np.float32)
    return M


def main():
    F, S = project.View("front"), project.View("side")
    masks = np.load(project.WORK / "masks.npz")
    mf, ms = masks["front"], masks["side"]

    peen = build_peen(F, S, mf, ms)
    pommel = build_pommel(F, S, mf, ms)
    grip_core, grip_wrap = build_grip_and_wraps(F, S, mf, ms)
    guard = build_crossguard(F, S, mf, ms)
    blade = build_blade(F, S, mf, ms)

    ink_shell = join([
        outline(peen, 0.0010),
        outline(pommel, 0.0012),
        outline(grip_core, 0.0011),
        outline(guard, 0.0012),
        outline(blade, 0.0010),
    ])

    save(
        "sword",
        {
            "peen": ("iron", peen),
            "pommel": ("iron", pommel),
            "grip_core": ("leather", grip_core),
            "grip_wrap": ("leather_dark", grip_wrap),
            "guard": ("iron", guard),
            "blade": ("steel", blade),
            "sword_ink": ("ink", ink_shell),
        },
    )


if __name__ == "__main__":
    main()
