"""Independent EN 1992-1-1:2004 reinforced concrete design reference."""

import math
from typing import Any, Dict, List, Optional, Tuple

ES = 200000.0  # EN 1992-1-1 §3.2.7(4): modulus of elasticity of reinforcing steel (MPa)
ECU3 = 0.0035  # EN 1992-1-1 §3.1.7(3): ultimate compressive strain for fck <= 50 MPa
EC2 = 0.002    # EN 1992-1-1 Table 3.1: strain at peak stress for fck <= 50 MPa
LAMBDA_BLOCK = 0.8  # EN 1992-1-1 §3.1.7(3) Eq. (3.19) for fck <= 50 MPa
ETA_BLOCK = 1.0     # EN 1992-1-1 §3.1.7(3) Eq. (3.21) for fck <= 50 MPa


def _clip_polygon_halfplane(
    poly: List[Tuple[float, float]], ux: float, uy: float, c_min: float
) -> List[Tuple[float, float]]:
    """Clip convex polygon to half-plane { (x, y) : x*ux + y*uy >= c_min }."""
    if not poly:
        return []
    out: List[Tuple[float, float]] = []
    n = len(poly)
    for i in range(n):
        p1 = poly[i]
        p2 = poly[(i + 1) % n]
        d1 = p1[0] * ux + p1[1] * uy - c_min
        d2 = p2[0] * ux + p2[1] * uy - c_min
        if d1 >= 0.0:
            out.append(p1)
            if d2 < 0.0:
                t = d1 / (d1 - d2)
                out.append((p1[0] + t * (p2[0] - p1[0]), p1[1] + t * (p2[1] - p1[1])))
        elif d2 >= 0.0:
            t = d1 / (d1 - d2)
            out.append((p1[0] + t * (p2[0] - p1[0]), p1[1] + t * (p2[1] - p1[1])))
    return out


def _poly_area_and_moments(poly: List[Tuple[float, float]]) -> Tuple[float, float, float]:
    """Return (area, integral y dA, integral z dA) for CCW polygon in (y, z)."""
    if len(poly) < 3:
        return 0.0, 0.0, 0.0
    a2 = 0.0
    my6 = 0.0
    mz6 = 0.0
    n = len(poly)
    for i in range(n):
        y1, z1 = poly[i]
        y2, z2 = poly[(i + 1) % n]
        cross = y1 * z2 - y2 * z1
        a2 += cross
        my6 += (y1 + y2) * cross
        mz6 += (z1 + z2) * cross
    return 0.5 * a2, my6 / 6.0, mz6 / 6.0


def _section_forces(
    b: float,
    h: float,
    bars: List[Tuple[float, float, float]],
    fcd: float,
    fyd: float,
    theta: float,
    x: float,
) -> Tuple[float, float, float]:
    """Compute (N, My, Mz) for compression direction theta and neutral axis depth x.

    Convention: positive My compresses +z face; positive Mz compresses +y face.
    Direction u = (sin(theta), cos(theta)) points toward the most compressed fiber:
    theta = 0 -> pure +z compression (+My); theta = pi/2 -> pure +y compression (+Mz).
    """
    uy = math.sin(theta)
    uz = math.cos(theta)
    rect = [(-b / 2.0, -h / 2.0), (b / 2.0, -h / 2.0), (b / 2.0, h / 2.0), (-b / 2.0, h / 2.0)]
    projs = [y * uy + z * uz for (y, z) in rect]
    s_max = max(projs)
    s_min = min(projs)
    h_proj = s_max - s_min

    # Concrete rectangular stress block clipped to depth LAMBDA_BLOCK * x
    block_depth = max(0.0, min(LAMBDA_BLOCK * x, h_proj))
    c_min = s_max - block_depth
    clipped = _clip_polygon_halfplane(rect, uy, uz, c_min)
    ac, int_y, int_z = _poly_area_and_moments(clipped)
    n_tot = ETA_BLOCK * fcd * ac
    my_tot = ETA_BLOCK * fcd * int_z
    mz_tot = ETA_BLOCK * fcd * int_y

    # Pivot point for strain profile (EN 1992-1-1 §6.1(5) / §3.1.7)
    # For x <= h_proj: extreme fiber at ecu3, zero strain at x.
    # For x > h_proj: pivot at d_piv = (1 - ec2/ecu3)*h_proj with strain ec2.
    d_piv = (1.0 - EC2 / ECU3) * h_proj

    for (yb, zb, area_b) in bars:
        d_bar = s_max - (yb * uy + zb * uz)
        if x <= 1e-12:
            eps = -fyd / ES
        elif x <= h_proj:
            eps = ECU3 * (1.0 - d_bar / x)
        else:
            # Linear through (d_piv, EC2) and (x, 0)
            eps = EC2 * (x - d_bar) / (x - d_piv)
        sigma = max(-fyd, min(fyd, ES * eps))
        # Subtract displaced concrete if bar lies inside the compression block
        if d_bar <= block_depth + 1e-12 and block_depth > 0.0:
            sigma_net = sigma - ETA_BLOCK * fcd
        else:
            sigma_net = sigma
        force = area_b * sigma_net
        n_tot += force
        my_tot += force * zb
        mz_tot += force * yb

    return n_tot, my_tot, mz_tot


def _solve_x_for_n(
    b: float,
    h: float,
    bars: List[Tuple[float, float, float]],
    fcd: float,
    fyd: float,
    theta: float,
    n_target: float,
) -> Optional[Tuple[float, float, float, float]]:
    """Bisect neutral axis depth x for fixed angle theta to match N = n_target."""
    uy = math.sin(theta)
    uz = math.cos(theta)
    h_proj = b * abs(uy) + h * abs(uz)

    # Check bounds: x = 0 (all tension) to x = very large (all compression)
    n_low, _, _ = _section_forces(b, h, bars, fcd, fyd, theta, 0.0)
    x_hi = 1e6 * h_proj
    n_hi, _, _ = _section_forces(b, h, bars, fcd, fyd, theta, x_hi)
    if n_target < n_low - 1e-6 or n_target > n_hi + 1e-6:
        return None

    lo = 0.0
    # Narrow upper bound using exponential search from h_proj
    hi = h_proj
    n_cur, _, _ = _section_forces(b, h, bars, fcd, fyd, theta, hi)
    if n_cur < n_target:
        lo = hi
        while hi < x_hi:
            hi *= 2.0
            n_cur, _, _ = _section_forces(b, h, bars, fcd, fyd, theta, hi)
            if n_cur >= n_target:
                break

    for _ in range(100):
        mid = 0.5 * (lo + hi)
        n_mid, my_mid, mz_mid = _section_forces(b, h, bars, fcd, fyd, theta, mid)
        if n_mid < n_target:
            lo = mid
        else:
            hi = mid
    x_sol = 0.5 * (lo + hi)
    n_sol, my_sol, mz_sol = _section_forces(b, h, bars, fcd, fyd, theta, x_sol)
    return x_sol, n_sol, my_sol, mz_sol


def solve_strain_compatibility(
    b: float,
    h: float,
    bars: List[Tuple[float, float, float]],
    fcd: float,
    fyd: float,
    n_ed: float,
    my_ed: float,
    mz_ed: float,
) -> Optional[Dict[str, float]]:
    """Find (theta, x) giving N = n_ed and (My, Mz) aligned with (my_ed, mz_ed)."""
    m_mag = math.hypot(my_ed, mz_ed)
    if m_mag <= 1e-12:
        return {"utilisation": 0.0, "angle": 0.0, "depth": 0.0, "my": 0.0, "mz": 0.0, "n": n_ed}

    target_angle = math.atan2(mz_ed, my_ed)  # angle in (My, Mz) plane; 0 -> +My, pi/2 -> +Mz

    def angle_error(theta: float) -> Optional[Tuple[float, float, float, float, float]]:
        res = _solve_x_for_n(b, h, bars, fcd, fyd, theta, n_ed)
        if res is None:
            return None
        x_s, n_s, my_s, mz_s = res
        ang_s = math.atan2(mz_s, my_s)
        diff = (ang_s - target_angle + math.pi) % (2.0 * math.pi) - math.pi
        return diff, x_s, n_s, my_s, mz_s

    # For pure uniaxial symmetric cases, check target_angle directly first
    direct = angle_error(target_angle)
    if direct is not None and abs(direct[0]) < 1e-9:
        _, x_s, n_s, my_s, mz_s = direct
        m_cap = math.hypot(my_s, mz_s)
        return {
            "utilisation": m_mag / m_cap if m_cap > 0 else float("inf"),
            "angle": target_angle,
            "depth": x_s,
            "my": my_s,
            "mz": mz_s,
            "n": n_s,
        }

    # Bracket around target_angle in [-pi/2, pi/2] offset
    n_scan = 72
    best = None
    prev_th = None
    prev_err = None
    for i in range(n_scan + 1):
        th = target_angle - math.pi / 2.0 + (math.pi * i / n_scan)
        ev = angle_error(th)
        if ev is None:
            continue
        err = ev[0]
        if prev_err is not None and prev_err * err <= 0.0 and abs(prev_err - err) < math.pi:
            lo_t, hi_t = prev_th, th
            e_lo = prev_err
            for _ in range(70):
                mid_t = 0.5 * (lo_t + hi_t)
                ev_m = angle_error(mid_t)
                if ev_m is None:
                    break
                if e_lo * ev_m[0] <= 0.0:
                    hi_t = mid_t
                else:
                    lo_t = mid_t
                    e_lo = ev_m[0]
            mid_t = 0.5 * (lo_t + hi_t)
            ev_f = angle_error(mid_t)
            if ev_f is not None:
                best = (mid_t, ev_f)
                break
        prev_th = th
        prev_err = err

    if best is None:
        return None
    th_f, (_, x_s, n_s, my_s, mz_s) = best
    m_cap = math.hypot(my_s, mz_s)
    return {
        "utilisation": m_mag / m_cap if m_cap > 0 else float("inf"),
        "angle": th_f,
        "depth": x_s,
        "my": my_s,
        "mz": mz_s,
        "n": n_s,
    }


def _alpha_cw(sigma_cp: float, fcd: float) -> float:
    """EN 1992-1-1 §6.2.3(3) Eqs. (6.11aN)-(6.11cN): compression chord factor."""
    if sigma_cp <= 0.0:
        return 1.0
    ratio = sigma_cp / fcd
    if ratio <= 0.25:
        return 1.0 + ratio
    if ratio <= 0.5:
        return 1.25
    if ratio <= 1.0:
        return 2.5 * (1.0 - ratio)
    return 0.0


def check_concrete(payload: Dict[str, Any], annex_override: Dict[str, Any] = None) -> Dict[str, Any]:
    """Evaluate all EN 1992-1-1 checks for a reinforced concrete member."""
    member = payload["member"]
    annex = dict(payload.get("annex") or {})
    if annex_override is not None:
        annex = dict(annex_override)

    # EN 1992-1-1 Table 2.1N, §3.1.6, §6.2.2, §6.2.3 recommended defaults
    gamma_c = annex.get("gamma_c", 1.5)
    gamma_s = annex.get("gamma_s", 1.15)
    alpha_cc = annex.get("alpha_cc", 1.0)
    cot_max = annex.get("cot_max", 2.5)
    crdc_num = annex.get("crdc", 0.18)

    b = float(member["b"])
    h = float(member["h"])
    d = float(member["d"])
    fck = float(member["fck"])
    fyk = float(member["fyk"])
    bars = [(float(p[0]), float(p[1]), float(p[2])) for p in member["bars"]]
    links = member.get("links")
    column = member.get("column")
    span = member.get("span")

    # Material design strengths: EN 1992-1-1 §3.1.6 Eq. (3.15), §3.2.7, Table 3.1
    fcd = alpha_cc * fck / gamma_c
    fyd = fyk / gamma_s
    fctm = 0.30 * (fck ** (2.0 / 3.0))  # Table 3.1 for fck <= 50 MPa
    ac = b * h
    as_total = sum(bar[2] for bar in bars)

    results = []

    # Optional span-to-depth check: EN 1992-1-1 §7.4.2 Eqs. (7.16a), (7.16b), (7.17)
    if span is not None:
        length = float(span["length"])
        k_sys = float(span["k"])
        as_req = float(span["required"])
        as_comp = float(span["compression"])
        sigma_s = float(span["stress"])

        rho0 = 1e-3 * math.sqrt(fck)
        rho = as_req / (b * d)
        rho_p = as_comp / (b * d)
        if rho <= rho0:
            ld_basic = k_sys * (
                11.0
                + 1.5 * math.sqrt(fck) * (rho0 / rho)
                + 3.2 * math.sqrt(fck) * ((rho0 / rho - 1.0) ** 1.5)
            )
        else:
            ld_basic = k_sys * (
                11.0
                + 1.5 * math.sqrt(fck) * (rho0 / (rho - rho_p))
                + (1.0 / 12.0) * math.sqrt(fck) * math.sqrt(rho_p / rho0)
            )
        ld_lim = ld_basic * (310.0 / sigma_s)
        ld_act = length / d
        results.append({
            "station": 0,
            "name": "span depth",
            "clause": "EN1992-1-1 7.4.2",
            "utilisation": ld_act / ld_lim,
            "values": {"actual": ld_act, "limit": ld_lim},
        })

    for st_idx, act in enumerate(payload["actions"]):
        n_ed = float(act.get("n", 0.0))
        vz_ed = abs(float(act.get("vz", 0.0)))
        my_ed = float(act.get("my", 0.0))
        mz_ed = float(act.get("mz", 0.0))

        # Tension and compression steel areas on faces relative to bending (for beams)
        if my_ed >= 0.0:
            as_tens = sum(bar[2] for bar in bars if bar[1] < 0.0)
            as_comp = sum(bar[2] for bar in bars if bar[1] > 0.0)
        else:
            as_tens = sum(bar[2] for bar in bars if bar[1] > 0.0)
            as_comp = sum(bar[2] for bar in bars if bar[1] < 0.0)

        # Reinforcement limits: §9.2.1.1 (beams) or §9.5.2 (columns)
        if column is not None:
            as_min = max(0.10 * abs(n_ed) / fyd, 0.002 * ac)  # Eq. (9.12N)
            as_max = 0.04 * ac  # §9.5.2(3): total area
            u_reinf = max(as_min / as_total, as_total / as_max)
            results.append({
                "station": st_idx,
                "name": "reinforcement",
                "clause": "EN1992-1-1 9.5.2",
                "utilisation": u_reinf,
                "values": {"area": as_total, "min": as_min, "max": as_max},
            })
        else:
            as_min = max(0.26 * (fctm / fyk) * b * d, 0.0013 * b * d)  # Eq. (9.1N)
            as_max = 0.04 * ac  # §9.2.1.1(3): tension or compression reinforcement individually
            u_reinf = max(as_min / as_tens, as_tens / as_max, as_comp / as_max)
            results.append({
                "station": st_idx,
                "name": "reinforcement",
                "clause": "EN1992-1-1 9.2.1.1",
                "utilisation": u_reinf,
                "values": {"area": as_tens, "min": as_min, "max": as_max},
            })

        # Shear: with links (§9.2.2 + §6.2.3) or without links (§6.2.2)
        if links is not None:
            asw_s = float(links["area_per_mm"])
            cot_th = float(links["cot"])
            # Minimum links: EN 1992-1-1 §9.2.2 Eq. (9.5N)
            asw_s_min = 0.08 * math.sqrt(fck) / fyk * b
            results.append({
                "station": st_idx,
                "name": "minimum links",
                "clause": "EN1992-1-1 (9.5N)",
                "utilisation": asw_s_min / asw_s,
                "values": {"required": asw_s_min},
            })
            # Shear resistance with links: EN 1992-1-1 §6.2.3 Eqs. (6.8), (6.9)
            z_arm = 0.9 * d
            nu1 = 0.6 * (1.0 - fck / 250.0)  # Eq. (6.6N)
            sigma_cp = n_ed / ac
            acw = _alpha_cw(sigma_cp, fcd)
            vrd_s = asw_s * z_arm * fyd * cot_th
            vrd_max = acw * b * z_arm * nu1 * fcd / (cot_th + 1.0 / cot_th)
            vrd = min(vrd_s, vrd_max)
            results.append({
                "station": st_idx,
                "name": "linked shear",
                "clause": "EN1992-1-1 (6.8,6.9)",
                "utilisation": vz_ed / vrd,
                "values": {"vs": vrd_s, "vmax": vrd_max},
            })
        else:
            # Shear without links: EN 1992-1-1 §6.2.2 Eqs. (6.2a), (6.2b), (6.3N)
            k_sh = min(1.0 + math.sqrt(200.0 / d), 2.0)
            asl = as_tens
            rho_l = min(asl / (b * d), 0.02)
            sigma_cp = min(n_ed / ac, 0.2 * fcd)
            crdc = crdc_num / gamma_c
            v_min = 0.035 * (k_sh ** 1.5) * math.sqrt(fck)
            vrc_a = (crdc * k_sh * ((100.0 * rho_l * fck) ** (1.0 / 3.0)) + 0.15 * sigma_cp) * b * d
            vrc_b = (v_min + 0.15 * sigma_cp) * b * d
            vrc = max(0.0, vrc_a, vrc_b)
            results.append({
                "station": st_idx,
                "name": "shear",
                "clause": "EN1992-1-1 (6.2a,b)",
                "utilisation": vz_ed / vrc if vrc > 0 else float("inf"),
                "values": {"k": k_sh, "rho": rho_l, "vrc": vrc},
            })

        # Pure axial resistance: EN 1992-1-1 §6.1
        if n_ed < 0.0:
            nr = as_total * fyd
            u_ax = abs(n_ed) / nr
        else:
            sigma_sc = min(ES * EC2, fyd)
            nr = ETA_BLOCK * fcd * ac + as_total * (sigma_sc - ETA_BLOCK * fcd)
            u_ax = n_ed / nr
        results.append({
            "station": st_idx,
            "name": "axial",
            "clause": "EN1992-1-1 6.1",
            "utilisation": u_ax,
            "values": {"nr": nr},
        })

        # Column nominal curvature second-order effects: EN 1992-1-1 §5.8.3.1, §5.8.8, §6.1(4)
        my_design = my_ed
        mz_design = mz_ed
        if column is not None and n_ed > 0.0:
            l0y, l0z = float(column["lengths"][0]), float(column["lengths"][1])
            creep = float(column["creep"])
            rm = float(column["rm"])
            dz = float(column["dz"])

            n_rel = n_ed / (ac * fcd)
            omega = as_total * fyd / (ac * fcd)
            a_fac = 1.0 / (1.0 + 0.2 * creep)
            b_fac = math.sqrt(1.0 + 2.0 * omega)

            nu = 1.0 + omega
            nbal = 0.4
            kr = max(0.0, min((nu - n_rel) / (nu - nbal), 1.0))  # Eq. (5.36)
            eyd = fyd / ES

            def axis_second_order(l0: float, dim: float, d_eff: float, m0: float, axis_name: str) -> float:
                i_rad = dim / math.sqrt(12.0)
                lam = l0 / i_rad  # Eq. (5.14)
                e0 = max(dim / 30.0, 20.0)  # §6.1(4)
                m_min = n_ed * e0
                height = column.get("height", 4000.0)
                reduction = min(1.0, max(2 / 3, math.sqrt(4000 / height)))
                ei = l0 * reduction / 400
                m1 = max(abs(m0) + n_ed * ei, m_min)  # §6.1(4) floor on the first-order moment
                m02, m01 = abs(m0) + n_ed * ei, rm * abs(m0) + n_ed * ei
                # §5.8.3.1(1): uniform moment where the end moment is the smaller part of m1
                uniform = abs(m0) <= n_ed * ei or m02 < m_min
                c_fac = 1.7 - (1.0 if uniform else m01 / m02)
                lam_lim = 20.0 * a_fac * b_fac * c_fac / math.sqrt(n_rel)  # Eq. (5.13N)
                if lam > lam_lim:
                    beta = 0.35 + fck / 200.0 - lam / 150.0  # Eq. (5.37)
                    k_phi = max(1.0 + beta * creep, 1.0)
                    inv_r0 = eyd / (0.45 * d_eff)  # Eq. (5.34)
                    inv_r = kr * k_phi * inv_r0
                    e2 = inv_r * l0 * l0 / 10  # Eq. (5.33), nominal curvature
                    m2 = n_ed * e2
                else:
                    m2 = 0.0
                results.append({
                    "station": st_idx,
                    "name": f"curvature {axis_name}",
                    "clause": "EN1992-1-1 (5.13N,5.33)",
                    "utilisation": 0.0,
                    "values": {"lambda": lam, "limit": lam_lim, "second": m2, "ei": ei, "total": m1 + m2,
                               "equivalent": max(0.6 * m02 + 0.4 * m01, 0.4 * m02, m_min),
                               "far": abs(rm * m0) + n_ed * ei},
                })
                sgn = -1.0 if m0 < 0.0 else 1.0
                return sgn * (m1 + m2)

            my_design = axis_second_order(l0y, h, d, my_ed, "y")
            mz_design = axis_second_order(l0z, b, dz, mz_ed, "z")

        # Strain compatibility bending / combined axial + biaxial bending: §3.1.7 / §6.1
        sc = solve_strain_compatibility(b, h, bars, fcd, fyd, n_ed, my_design, mz_design)
        if sc is not None:
            results.append({
                "station": st_idx,
                "name": "strain compatibility",
                "clause": "EN1992-1-1 3.1.7 / 6.1",
                "utilisation": sc["utilisation"],
                "values": {
                    "angle": sc["angle"],
                    "depth": sc["depth"],
                    "my": sc["my"],
                    "mz": sc["mz"],
                    "n": sc["n"],
                },
            })

    return {"checks": results}
