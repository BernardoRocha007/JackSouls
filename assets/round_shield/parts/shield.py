"""Escudo Redondo de Madeira e Ferro (JackSouls) — MeshCrafter3D Stage 1 (Grey Form + Full Detail).
Constrói:
- Corpo redondo em 7 tábuas verticais de madeira com frestas reais e talhos profundos de batalha na frente
- Aro externo de ferro chanfrado (U-channel) lendo cada dente/lasca do contorno da referência + 16 rebites (frente e costas)
- Calota central de ferro (umbo/boss) com aba rebitada (8 rebites) e domo amassado em batalha
- Face traseira rebaixada com alça de ferro em U encapada em couro (2 chapas + 4 rebites)
- Tira traseira de couro arqueada para o antebraço com fivela retangular de ferro, pino e ponta furada
"""
import pathlib
import sys
import numpy as np

SKILL = pathlib.Path("/home/dtgi/.gemini/config/skills/meshcrafter3d/scripts")
sys.path.insert(0, str(SKILL))

from meshkit import Mesh, box, curve, join, loft, outline, place, rings, save, sphere, sweep, tube  # noqa: E402
import project  # noqa: E402


def measure_polar_rim(F, mf, cx, cz, n_ang=180):
    """Mede o raio externo exato (incluindo lascas de batalha) em 180 ângulos ao redor do escudo."""
    angles = np.linspace(0.0, 2.0 * np.pi, n_ang, endpoint=False)
    radii = np.zeros(n_ang)
    for i, a in enumerate(angles):
        dx, dz = np.cos(a), np.sin(a)
        best = 0.275
        for dist in np.linspace(0.240, 0.305, 130):
            col, row = F.pixel([cx + dx * dist, 0.0, cz + dz * dist])
            ri, ci = int(round(row)), int(round(col))
            if 0 <= ri < mf.shape[0] and 0 <= ci < mf.shape[1] and mf[ri, ci]:
                best = dist
        radii[i] = best
    return angles, radii


def build_wooden_planks(cx, cz, r_wood):
    """Disco de madeira com 7 tábuas verticais (frestas em V reais) e talhos de batalha esculpidos na frente."""
    # Posições X das 6 frestas entre as 7 tábuas (lidas da referência)
    seams_x = np.array([-0.175, -0.112, -0.048, +0.016, +0.084, +0.156])

    # Talhos de batalha frontais: segmentos (x0, z0, x1, z1, largura, profundidade)
    slashes = [
        (-0.205, cz + 0.145, -0.125, cz + 0.035, 0.0065, 0.0045),  # X superior esquerdo (1)
        (-0.200, cz + 0.055, -0.120, cz + 0.155, 0.0060, 0.0040),  # X superior esquerdo (2)
        (-0.185, cz - 0.085, -0.085, cz - 0.195, 0.0065, 0.0045),  # X inferior esquerdo (1)
        (-0.175, cz - 0.180, -0.095, cz - 0.095, 0.0055, 0.0038),  # X inferior esquerdo (2)
        (+0.065, cz - 0.195, +0.205, cz - 0.045, 0.0065, 0.0045),  # Talho longo inferior direito
        (+0.115, cz - 0.095, +0.170, cz - 0.190, 0.0055, 0.0038),  # Cruzado inferior direito
        (-0.075, cz + 0.135, -0.010, cz + 0.180, 0.0050, 0.0035),  # Corte curto topo
        (+0.135, cz + 0.075, +0.165, cz + 0.105, 0.0140, 0.0055),  # Lasca funda superior direita
        (-0.205, cz - 0.020, -0.185, cz + 0.005, 0.0120, 0.0050),  # Lasca meio esquerdo
    ]

    def seg_dist(px, pz, x0, z0, x1, z1):
        vx, vz = x1 - x0, z1 - z0
        wx, wz = px - x0, pz - z0
        L2 = vx * vx + vz * vz + 1e-12
        t = np.clip((wx * vx + wz * vz) / L2, 0.0, 1.0)
        dx = px - (x0 + t * vx)
        dz = pz - (z0 + t * vz)
        return np.hypot(dx, dz)

    n_ang = 240
    angles = np.linspace(0.0, 2.0 * np.pi, n_ang, endpoint=False)
    cos_a, sin_a = np.cos(angles), np.sin(angles)

    # 28 camadas radiais densas para frestas verticais das 7 tábuas e cortes em X bem nítidos
    r_fracs = list(np.linspace(0.03, 0.97, 27)) + [1.00]
    ring_layers = []
    ink_layers = []

    # Face frontal (-Y): levemente abaulada (+4mm no centro) com frestas e talhos marcados em nanquim
    for rf in r_fracs:
        rr = r_wood * rf
        xs = cx + rr * cos_a
        zs = cz + rr * sin_a
        dome_y = -0.011 - 0.0035 * (1.0 - rf * rf)
        ys = np.full(n_ang, dome_y)
        ink_v = np.zeros(n_ang, np.float32)

        # Sombra sob a aba interna do aro e da calota central
        ink_v = np.maximum(ink_v, np.clip((rf - 0.86) / 0.06, 0.0, 0.65))
        ink_v = np.maximum(ink_v, np.clip((0.49 - rf) / 0.04, 0.0, 0.55))

        # Frestas verticais das 7 tábuas
        for sx in seams_x:
            d_seam = np.abs(xs - sx)
            g = np.clip(1.0 - d_seam / 0.0036, 0.0, 1.0)
            ys += 0.0032 * g
            ink_v = np.maximum(ink_v, np.clip(1.0 - d_seam / 0.0042, 0.0, 1.0) * 0.95)

        # Talhos e lascas de batalha
        for x0, z0, x1, z1, w_s, d_s in slashes:
            ds = seg_dist(xs, zs, x0, z0, x1, z1)
            g = np.clip(1.0 - ds / w_s, 0.0, 1.0)
            ys += d_s * g
            ink_v = np.maximum(ink_v, (g ** 0.7) * 0.98)

        ring_layers.append(np.c_[xs, ys, zs])
        ink_layers.append(ink_v)

    # Face traseira (+Y): mais escura/rebaixada dentro do aro, com as 6 frestas e corte diagonal traseiro
    back_slashes = [
        (-0.045, cz - 0.165, +0.045, cz - 0.085, 0.0055),
        (+0.115, cz + 0.015, +0.185, cz + 0.095, 0.0050),
    ]
    for rf in reversed(r_fracs):
        rr = r_wood * rf
        xs = cx + rr * cos_a
        zs = cz + rr * sin_a
        ys = np.full(n_ang, +0.011)
        ink_v = np.full(n_ang, 0.28, np.float32)  # madeira traseira sombreada como na referência
        ink_v = np.maximum(ink_v, np.clip((rf - 0.84) / 0.07, 0.0, 0.78))
        for sx in seams_x:
            d_seam = np.abs(xs - sx)
            ys -= 0.0026 * np.clip(1.0 - d_seam / 0.0036, 0.0, 1.0)
            ink_v = np.maximum(ink_v, np.clip(1.0 - d_seam / 0.0042, 0.0, 1.0) * 0.95)
        for x0, z0, x1, z1, w_s in back_slashes:
            ds = seg_dist(xs, zs, x0, z0, x1, z1)
            ink_v = np.maximum(ink_v, np.clip(1.0 - ds / w_s, 0.0, 1.0) * 0.92)
        ring_layers.append(np.c_[xs, ys, zs])
        ink_layers.append(ink_v)

    M = loft(np.array(ring_layers, float), caps=True)
    M.a["ink"] = np.r_[np.array(ink_layers, np.float32).ravel(), 0.5, 0.35]
    return M


def build_iron_rim(cx, cz, angles, r_outer, r_inner):
    """Aro externo de ferro chanfrado abraçando frente, borda externa (com dentes) e costas."""
    cos_a, sin_a = np.cos(angles), np.sin(angles)
    # Seção transversal fechada (sentido ao redor do tubo anelar do aro)
    # (peso em r_inner..r_outer: 0=inner, 1=outer; coordenada Y em metros)
    sec = [
        (0.00, -0.0115),  # encosta na madeira frontal
        (0.04, -0.0185),  # degrau interno chanfrado frontal
        (0.78, -0.0195),  # face plana frontal do aro
        (0.97, -0.0145),  # chanfro externo frontal
        (1.00, -0.0060),  # borda externa frontal
        (1.00, +0.0080),  # borda externa traseira
        (0.97, +0.0165),  # chanfro externo traseiro
        (0.78, +0.0210),  # face plana traseira do aro (mais alta p/ rebaixar madeira)
        (0.04, +0.0200),  # degrau interno traseiro
        (0.00, +0.0105),  # encosta na madeira traseira
    ]
    n_ang = len(angles)
    n_sec = len(sec)
    P = np.zeros((n_ang, n_sec, 3), float)
    for j, (u_r, y_val) in enumerate(sec):
        rr = r_inner + (r_outer - r_inner) * u_r
        P[:, j, 0] = cx + rr * cos_a
        P[:, j, 1] = y_val
        P[:, j, 2] = cz + rr * sin_a

    # Malha toroidal fechada nos dois sentidos (sem bordas abertas)
    from meshkit import grid_faces
    F_idx = grid_faces(n_ang, n_sec, closed_rows=True, closed_cols=True)
    return Mesh(P.reshape(-1, 3), F_idx).outward()


def build_boss_umbo(cx, cz, r_flange, r_dome):
    """Calota central frontal de ferro: aba circular chanfrada + domo hemisférico com 3 amassados."""
    n_ang = 96
    angles = np.linspace(0.0, 2.0 * np.pi, n_ang, endpoint=False)
    cos_a, sin_a = np.cos(angles), np.sin(angles)

    # Perfil da frente (-Y) do centro do domo até a aba externa, fechando por trás dentro da madeira
    ring_layers = []
    # 1) Domo central (r = 0.03 * r_dome .. 1.0 * r_dome)
    for u in np.linspace(0.04, 1.0, 14):
        rr = r_dome * u
        xs = cx + rr * cos_a
        zs = cz + rr * sin_a
        # Altura esférica saltando até y = -0.066 m
        h_dome = np.sqrt(max(0.0, 1.0 - u * u)) * 0.046
        ys = np.full(n_ang, -0.020 - h_dome)

        # 3 amassados de batalha fiéis à referência frontal
        for dx_d, dz_d, rad_d, dep_d in [
            (-0.024, +0.022, 0.022, 0.0065),  # Cratera maior superior-direita na vista (x<0 ou x>0: col<325 => x<0!)
            (+0.022, -0.014, 0.015, 0.0042),  # Amassado menor inferior-direito
            (-0.010, -0.028, 0.013, 0.0035),  # Marca inferior
        ]:
            dd = np.hypot(xs - (cx + dx_d), zs - (cz + dz_d))
            ys += dep_d * np.clip(1.0 - (dd / rad_d) ** 2, 0.0, 1.0)

        ring_layers.append(np.c_[xs, ys, zs])

    # 2) Aba plana (flange) onde ficam os 8 rebites
    for rr, yv in [
        (r_dome * 1.03, -0.0215),
        (r_flange * 0.94, -0.0205),
        (r_flange * 1.00, -0.0155),
        (r_flange * 1.00, -0.0100),  # penetra 4mm na madeira p/ união sólida
        (r_dome * 0.50, -0.0100),
        (r_dome * 0.04, -0.0100),
    ]:
        ring_layers.append(np.c_[cx + rr * cos_a, np.full(n_ang, yv), cz + rr * sin_a])

    return loft(np.array(ring_layers, float), caps=True)


def make_rivet_proto(radius=0.0075, height=0.0055):
    """Protótipo de rebite abobadado apontando para +Z local (usado com place())."""
    return sphere((0.0, 0.0, 0.0), radius, n=16, squash=(1.0, 1.0, height / radius))


def build_rear_handle(B):
    """Alça traseira de ferro em U encapada em couro + 2 chapas retangulares + 4 rebites."""
    # Na vista traseira (ref-back.png), a alça fica em col_mid=212.5, chapas em rows 174..216 e 428..470
    p_top = B.at(212.5, 195.0)
    p_bot = B.at(212.5, 449.0)
    hx = float(p_top[0])
    z_top, z_bot = float(p_top[2]), float(p_bot[2])

    # 2 chapas retangulares chanfradas cravadas na madeira traseira (y = +0.009 .. +0.0165)
    plate_w = abs(float(B.at(253, 195)[0] - B.at(172, 195)[0]))  # ~0.078 m
    plate_h = abs(float(B.at(212, 174)[2] - B.at(212, 216)[2]))  # ~0.041 m
    top_plate = box((hx, 0.013, z_top), (plate_w, 0.008, plate_h), bevel=0.002)
    bot_plate = box((hx, 0.013, z_bot), (plate_w, 0.008, plate_h), bevel=0.002)
    plates = join([top_plate, bot_plate])

    # Barra de ferro em U saindo das chapas até y = +0.062 m
    y_grip = 0.058
    bar_pts = curve(
        [
            [hx, 0.011, z_top],
            [hx, 0.036, z_top - 0.003],
            [hx, y_grip, z_top - 0.018],
            [hx, y_grip, 0.5 * (z_top + z_bot)],
            [hx, y_grip, z_bot + 0.018],
            [hx, 0.036, z_bot + 0.003],
            [hx, 0.011, z_bot],
        ],
        64,
        corners=(2, 4),
    )
    bar = tube(bar_pts, 0.0105, sides=16)

    # Enrolamento de tiras de couro no trecho vertical central da barra
    z_w0, z_w1 = z_bot + 0.034, z_top - 0.034
    zw = np.linspace(z_w0, z_w1, 48)
    # Leve ondulação das 7 voltas de couro
    rw = 0.0128 + 0.0009 * np.sin((zw - z_w0) / (z_w1 - z_w0) * 7.0 * 2.0 * np.pi)
    wrap_core = loft(rings(np.c_[np.full_like(zw, hx), np.full_like(zw, y_grip), zw], rw, rw, rw, n=24))

    # Costura helicoidal do couro da alça
    th = np.linspace(0.0, 1.0, 140)
    zh = z_w0 + (z_w1 - z_w0) * th
    ang = th * 6.5 * 2.0 * np.pi
    helix = tube(np.c_[hx + 0.0132 * np.cos(ang), y_grip + 0.0132 * np.sin(ang), zh], 0.0012, sides=8)
    wraps = join([wrap_core, helix])

    # 4 posições de rebite nas chapas (2 em cima, 2 embaixo)
    rivet_mats = []
    for r_row in (195.0, 449.0):
        for r_col in (186.0, 239.0):
            pr = B.at(r_col, r_row)
            rivet_mats.append(place((float(pr[0]), 0.0165, float(pr[2])), x=(1, 0, 0), y=(0, 0, 1), z=(0, 1, 0)))

    return plates, bar, wraps, rivet_mats


def build_rear_strap_and_buckle(B):
    """Tira traseira de couro arqueada + fivela retangular de ferro com pino + ponta pendente."""
    # Lado direito da vista traseira (cols ~405..465):
    # Topo ancorado em (col 448, row 182), passa pela fivela em (col 412, row 354), base ancorada em (col 454, row 460),
    # e ponta livre da tira descendo até (col 408, row 482)!
    p_anc_top = B.at(448.0, 180.0)
    p_mid_up = B.at(432.0, 265.0)
    p_buckle = B.at(413.0, 354.0)
    p_tail = B.at(409.0, 482.0)
    p_anc_bot = B.at(454.0, 462.0)

    # Perfil retangular achatado de tira de couro (largura ~34 mm, espessura ~5.5 mm)
    strap_prof = np.array([
        [-0.017, -0.0028],
        [+0.017, -0.0028],
        [+0.018,  0.0000],
        [+0.017, +0.0028],
        [-0.017, +0.0028],
        [-0.018,  0.0000],
    ])

    # Tira superior: sai da madeira (y=+0.011), arqueia para fora (y=+0.054 p/ passar o antebraço),
    # passa pela fivela (y=+0.044) e desce como língua pendente até row 482 (y=+0.036)!
    upper_pts = curve(
        [
            [p_anc_top[0], 0.010, p_anc_top[2]],
            [p_anc_top[0], 0.026, p_anc_top[2] - 0.025],
            [p_mid_up[0],  0.054, p_mid_up[2]],
            [p_buckle[0],  0.044, p_buckle[2]],
            [0.5 * (p_buckle[0] + p_tail[0]), 0.039, 0.5 * (p_buckle[2] + p_tail[2])],
            [p_tail[0],    0.034, p_tail[2]],
        ],
        60,
    )
    scales_up = np.ones(len(upper_pts))
    scales_up[-10:] = np.linspace(1.0, 0.42, 10)  # Ponta chanfrada em V da tira de couro
    strap_upper = sweep(upper_pts, up=(0.0, 1.0, 0.0), profile=strap_prof, scale=scales_up)

    # Tira inferior de ancoragem: prende a fivela de volta na madeira embaixo
    lower_pts = curve(
        [
            [p_buckle[0],  0.041, p_buckle[2] - 0.008],
            [0.5 * (p_buckle[0] + p_anc_bot[0]), 0.030, 0.5 * (p_buckle[2] + p_anc_bot[2])],
            [p_anc_bot[0], 0.010, p_anc_bot[2]],
        ],
        28,
    )
    strap_lower = sweep(lower_pts, up=(0.0, 1.0, 0.0), profile=strap_prof * 0.92)

    # Abas retangulares de fixação da tira na madeira (topo e base) + 4 rebites
    tab_top = box((float(p_anc_top[0]), 0.013, float(p_anc_top[2])), (0.038, 0.007, 0.026), bevel=0.0018)
    tab_bot = box((float(p_anc_bot[0]), 0.013, float(p_anc_bot[2])), (0.038, 0.007, 0.026), bevel=0.0018)
    straps = join([strap_upper, strap_lower, tab_top, tab_bot])

    # Furos escuros na tira de couro (acima e abaixo da fivela, como na referência)
    hole_ink = np.zeros(len(straps.v), np.float32)
    for hc, hr in [(426.0, 272.0), (422.0, 296.0), (418.0, 318.0), (411.0, 412.0), (410.0, 438.0)]:
        hp = B.at(hc, hr)
        d_hole = np.hypot(straps.v[:, 0] - float(hp[0]), straps.v[:, 2] - float(hp[2]))
        hole_ink = np.maximum(hole_ink, np.clip(1.0 - d_hole / 0.0048, 0.0, 1.0))
    straps.a["ink"] = hole_ink

    # Fivela retangular de ferro + pino central
    bx, bz = float(p_buckle[0]), float(p_buckle[2])
    by = 0.045
    bw, bh = 0.025, 0.028
    buckle_ring = curve(
        [
            [bx - bw, by, bz + bh],
            [bx + bw, by, bz + bh],
            [bx + bw, by, bz - bh],
            [bx - bw, by, bz - bh],
        ],
        48,
        closed=True,
        corners=(0, 1, 2, 3),
    )
    buckle_frame = tube(buckle_ring, 0.0042, sides=10, closed=True)
    buckle_pin = tube(np.array([[bx, by - 0.002, bz + 0.002], [bx - 0.002, by + 0.005, bz - bh - 0.003]]), 0.0026, sides=8)
    buckle = join([buckle_frame, buckle_pin])

    strap_rivets = []
    for px_c, pz_c in [(float(p_anc_top[0]), float(p_anc_top[2])), (float(p_anc_bot[0]), float(p_anc_bot[2]))]:
        for dx_r in (-0.010, +0.010):
            strap_rivets.append(place((px_c + dx_r, 0.016, pz_c), x=(1, 0, 0), y=(0, 0, 1), z=(0, 1, 0)))

    return straps, buckle, strap_rivets


def main():
    F, B = project.View("front"), project.View("back")
    masks = np.load(project.WORK / "masks.npz")
    mf = masks["front"]

    p_center = F.at(325.5, 324.5)
    cx, cz = float(p_center[0]), float(p_center[2])

    angles, r_outer = measure_polar_rim(F, mf, cx, cz, n_ang=180)
    r_mean = float(np.mean(r_outer))
    r_inner = r_mean * 0.818
    r_wood = r_mean * 0.92
    r_flange = r_mean * 0.433
    r_dome = r_mean * 0.315

    planks = build_wooden_planks(cx, cz, r_wood)
    rim = build_iron_rim(cx, cz, angles, r_outer, r_inner)
    boss = build_boss_umbo(cx, cz, r_flange, r_dome)
    rivet_proto = make_rivet_proto(0.0072, 0.0052)

    # 16 rebites frontais + 16 rebites traseiros no aro + 8 rebites na aba da calota central
    all_rivets = []
    r_rim_mid = 0.5 * (r_inner + r_mean * 0.985)
    for k in range(16):
        ang = k * (2.0 * np.pi / 16.0)
        rx = cx + r_rim_mid * np.cos(ang)
        rz = cz + r_rim_mid * np.sin(ang)
        # Frente (aponta para -Y)
        all_rivets.append(place((rx, -0.0195, rz), x=(1, 0, 0), y=(0, 0, 1), z=(0, -1, 0)))
        # Costas (aponta para +Y)
        all_rivets.append(place((rx, +0.0210, rz), x=(1, 0, 0), y=(0, 0, 1), z=(0, +1, 0)))

    r_boss_riv = 0.5 * (r_dome * 1.03 + r_flange * 0.96)
    for k in range(8):
        ang = k * (2.0 * np.pi / 8.0)
        rx = cx + r_boss_riv * np.cos(ang)
        rz = cz + r_boss_riv * np.sin(ang)
        all_rivets.append(place((rx, -0.0210, rz), x=(1, 0, 0), y=(0, 0, 1), z=(0, -1, 0), scale=0.92))

    plates, handle_bar, handle_wraps, handle_rivs = build_rear_handle(B)
    straps, buckle, strap_rivs = build_rear_strap_and_buckle(B)
    rear_rivets = handle_rivs + strap_rivs

    ink_shell = join([
        outline(rim, 0.0012),
        outline(boss, 0.0011),
        outline(handle_bar, 0.0010),
        outline(handle_wraps, 0.0010),
        outline(straps, 0.0010),
        outline(buckle, 0.0009),
    ])

    save(
        "shield",
        {
            "planks": ("wood", planks),
            "iron_rim": ("iron", rim),
            "boss_umbo": ("iron", boss),
            "rim_and_boss_rivets": ("iron", rivet_proto, np.array(all_rivets)),
            "handle_plates": ("iron", plates),
            "handle_bar": ("iron", handle_bar),
            "handle_wraps": ("handle_leather", handle_wraps),
            "forearm_strap": ("strap_leather", straps),
            "strap_buckle": ("iron", buckle),
            "rear_mount_rivets": ("iron", rivet_proto, np.array(rear_rivets)),
            "shield_ink": ("ink", ink_shell),
        },
    )


if __name__ == "__main__":
    main()
