"""Independent EN 1993-1-1:2005 (+ EN 1993-1-5:2006 §§4.2-4.3) steel design reference."""

import math
from typing import Any, Dict, Tuple

E_STEEL = 210000.0  # EN 1993-1-1 §3.2.6: modulus of elasticity (MPa)
G_STEEL = 81000.0   # EN 1993-1-1 §3.2.6: shear modulus (MPa)


def _classify_outstand_comp(ct: float, eps: float) -> int:
    """EN 1993-1-1 Table 5.2 (sheet 2): outstand flange in compression."""
    if ct <= 9.0 * eps:
        return 1
    if ct <= 10.0 * eps:
        return 2
    if ct <= 14.0 * eps:
        return 3
    return 4


def _classify_internal_comp(ct: float, eps: float) -> int:
    """EN 1993-1-1 Table 5.2 (sheet 1): internal compression part."""
    if ct <= 33.0 * eps:
        return 1
    if ct <= 38.0 * eps:
        return 2
    if ct <= 42.0 * eps:
        return 3
    return 4


def _classify_internal_bend(ct: float, eps: float) -> int:
    """EN 1993-1-1 Table 5.2 (sheet 1): internal part in pure bending."""
    if ct <= 72.0 * eps:
        return 1
    if ct <= 83.0 * eps:
        return 2
    if ct <= 124.0 * eps:
        return 3
    return 4


def _classify_chs(dt: float, eps: float) -> int:
    """EN 1993-1-1 Table 5.2 (sheet 3): tubular sections."""
    e2 = eps * eps
    if dt <= 50.0 * e2:
        return 1
    if dt <= 70.0 * e2:
        return 2
    if dt <= 90.0 * e2:
        return 3
    return 4


def _rho_internal_comp(ct: float, eps: float) -> float:
    """EN 1993-1-5 §4.4 Eq. (4.2), Table 4.1: internal plate in uniform compression (psi=1, k_sigma=4)."""
    lam_p = ct / (28.4 * eps * math.sqrt(4.0))
    if lam_p <= 0.5 + math.sqrt(0.085 - 0.055 * 1.0):
        return 1.0
    return min(1.0, (lam_p - 0.055 * (3.0 + 1.0)) / (lam_p * lam_p))


def _rho_outstand_comp(ct: float, eps: float) -> float:
    """EN 1993-1-5 §4.4 Eq. (4.3), Table 4.2: outstand plate in uniform compression (psi=1, k_sigma=0.43)."""
    lam_p = ct / (28.4 * eps * math.sqrt(0.43))
    if lam_p <= 0.748:
        return 1.0
    return min(1.0, (lam_p - 0.188) / (lam_p * lam_p))


def _class4_effective(
    shape: Dict[str, Any],
    plates: Dict[str, float],
    area: float,
    iy: float,
    iz: float,
    eps: float,
) -> Tuple[float, float, float]:
    """Compute (A_eff, W_eff_y, W_eff_z) per EN 1993-1-5 §§4.2-4.4 (uniform compression)."""
    tf = float(plates["tf"])
    tw = float(plates["tw"])
    if "I" in shape:
        fl = float(shape["I"]["flange"])
        wb = float(shape["I"]["web"])
        cf = fl * tf
        cw = wb * tw
        b = 2.0 * cf + tw
        h = cw + 2.0 * tf
        rho_f = _rho_outstand_comp(fl, eps)
        rho_w = _rho_internal_comp(wb, eps)

        bw_rem = (1.0 - rho_w) * cw
        da_w = bw_rem * tw
        diy_w = tw * (bw_rem ** 3) / 12.0
        diz_w = bw_rem * (tw ** 3) / 12.0

        bf_rem = (1.0 - rho_f) * cf
        zf = 0.5 * (cw + tf)
        yf_c = 0.5 * b - 0.5 * bf_rem
        da_f = 4.0 * bf_rem * tf
        diy_f = 4.0 * (bf_rem * (tf ** 3) / 12.0 + bf_rem * tf * zf * zf)
        diz_f = 4.0 * (tf * (bf_rem ** 3) / 12.0 + bf_rem * tf * yf_c * yf_c)

        a_eff = area - da_w - da_f
        iy_eff = iy - diy_w - diy_f
        iz_eff = iz - diz_w - diz_f
        wy_eff = iy_eff / (0.5 * h)
        # Remaining extreme fiber in z-bending is at (0.5 * b - bf_rem)
        wz_eff = iz_eff / (0.5 * b - bf_rem)
        return a_eff, wy_eff, wz_eff

    if "Rhs" in shape:
        fl = float(shape["Rhs"]["flange"])
        wb = float(shape["Rhs"]["web"])
        cf = fl * tf
        cw = wb * tw
        b = cf + 2.0 * tw
        h = cw + 2.0 * tf
        rho_f = _rho_internal_comp(fl, eps)
        rho_w = _rho_internal_comp(wb, eps)

        bw_rem = (1.0 - rho_w) * cw
        yw = 0.5 * (cf + tw)
        da_w = 2.0 * bw_rem * tw
        diy_w = 2.0 * tw * (bw_rem ** 3) / 12.0
        diz_w = 2.0 * (bw_rem * (tw ** 3) / 12.0 + bw_rem * tw * yw * yw)

        bf_rem = (1.0 - rho_f) * cf
        zf = 0.5 * (cw + tf)
        da_f = 2.0 * bf_rem * tf
        diy_f = 2.0 * (bf_rem * (tf ** 3) / 12.0 + bf_rem * tf * zf * zf)
        diz_f = 2.0 * tf * (bf_rem ** 3) / 12.0

        a_eff = area - da_w - da_f
        iy_eff = iy - diy_w - diy_f
        iz_eff = iz - diz_w - diz_f
        wy_eff = iy_eff / (0.5 * h)
        wz_eff = iz_eff / (0.5 * b)
        return a_eff, wy_eff, wz_eff

    raise ValueError("Class 4 effective properties only supported for I and Rhs.")


def _chi_flexural(lam: float, alpha: float) -> float:
    """EN 1993-1-1 §6.3.1.2 Eq. (6.49): flexural buckling reduction factor."""
    if lam <= 0.2:
        return 1.0
    phi = 0.5 * (1.0 + alpha * (lam - 0.2) + lam * lam)
    return min(1.0, 1.0 / (phi + math.sqrt(phi * phi - lam * lam)))


def _chi_lt_general(lam_lt: float, alpha_lt: float) -> float:
    """EN 1993-1-1 §6.3.2.2 Eq. (6.56): LTB reduction factor, general case."""
    if lam_lt <= 0.2:
        return 1.0
    phi = 0.5 * (1.0 + alpha_lt * (lam_lt - 0.2) + lam_lt * lam_lt)
    return min(1.0, 1.0 / (phi + math.sqrt(phi * phi - lam_lt * lam_lt)))


def _chi_lt_rolled(lam_lt: float, alpha_lt: float, lam_lt0: float, beta_lt: float) -> float:
    """EN 1993-1-1 §6.3.2.3 Eq. (6.57): LTB reduction factor, rolled/equivalent welded."""
    if lam_lt <= lam_lt0:
        return 1.0
    phi = 0.5 * (1.0 + alpha_lt * (lam_lt - lam_lt0) + beta_lt * lam_lt * lam_lt)
    val = 1.0 / (phi + math.sqrt(phi * phi - beta_lt * lam_lt * lam_lt))
    return min(1.0, 1.0 / (lam_lt * lam_lt), val)


def _compute_mcr(comp: Dict[str, Any], iz: float) -> float:
    """Elastic critical moment M_cr (3-factor formula for doubly symmetric sections)."""
    length = float(comp["length"])
    k = float(comp.get("k", 1))
    kw = float(comp.get("kw", 1))
    it = float(comp["it"])
    iw = float(comp["iw"])
    load = comp["load"]

    if load == "UniformMoment":
        c1, c2, zg = 1.0, 0.0, 0.0
    elif isinstance(load, dict) and ("C1" in load or "Stations" in load):
        diagram = load.get("C1", load.get("Stations"))
        c1 = diagram["factor"] if "C1" in load else 1
        c2, zg = diagram["c2"], diagram["zg"]
    elif isinstance(load, dict) and "Distributed" in load:
        c1, c2, zg = 1.132, 0.459, float(load["Distributed"])
    elif isinstance(load, dict) and "Midpoint" in load:
        c1, c2, zg = 1.365, 0.553, float(load["Midpoint"])
    else:
        raise ValueError(f"Unsupported load case: {load}")

    kl = k * length
    ncr_z = (math.pi ** 2) * E_STEEL * iz / (kl * kl)
    rad = ((k / kw) ** 2) * (iw / iz) + (kl * kl * G_STEEL * it) / ((math.pi ** 2) * E_STEEL * iz) + (c2 * zg) ** 2
    return c1 * ncr_z * (math.sqrt(rad) - c2 * zg)


def check_steel(payload: Dict[str, Any], annex_override: Dict[str, Any] = None) -> Dict[str, Any]:
    """Evaluate all EN 1993-1-1 checks for a steel member across stations."""
    member = payload["member"]
    annex = dict(payload.get("annex") or {})
    if annex_override is not None:
        annex = dict(annex_override)

    # EN 1993-1-1 §6.1 & §6.3.2.3 recommended defaults
    gm0 = annex.get("m0", 1.0)
    gm1 = annex.get("m1", 1.0)
    gm2 = annex.get("m2", 1.25)
    beta_lt = annex.get("beta_lt", 0.75)
    lam_lt0 = annex.get("lambda_lt0", 0.4)

    shape = member["shape"]
    area = float(member["area"])
    iy = float(member["iy"])
    iz = float(member["iz"])
    wy_el = float(member["wy"])
    wz_el = float(member["wz"])
    avy = float(member["avy"])
    avz = float(member["avz"])
    fy = float(member["fy"])
    ly, lz = float(member["lengths"][0]), float(member["lengths"][1])
    ay, az = float(member["alpha"][0]), float(member["alpha"][1])
    net = member.get("net")
    plates = member.get("plates")
    plastic = member.get("plastic")
    wt = member.get("wt")
    lateral = member["lateral"]
    method = member["method"]

    eps = math.sqrt(235.0 / fy)  # Table 5.2

    # Shear resistances: EN 1993-1-1 §6.2.6 Eq. (6.18)
    vpl_y = avy * (fy / math.sqrt(3.0)) / gm0
    vpl_z = avz * (fy / math.sqrt(3.0)) / gm0

    # Torsion resistance: EN 1993-1-1 §6.2.7 Eq. (6.26)
    trd = float(wt) * (fy / math.sqrt(3.0)) / gm0 if wt is not None else None

    # Elastic critical loads: EN 1993-1-1 §6.3.1.2 (gross stiffness)
    ncr_y = (math.pi ** 2) * E_STEEL * iy / (ly * ly)
    ncr_z = (math.pi ** 2) * E_STEEL * iz / (lz * lz)

    results = []

    for st_idx, act in enumerate(payload["actions"]):
        n = float(act.get("n", 0.0))
        vy = abs(float(act.get("vy", 0.0)))
        vz = abs(float(act.get("vz", 0.0)))
        my = abs(float(act.get("my", 0.0)))
        mz = abs(float(act.get("mz", 0.0)))
        t_act = abs(float(act.get("t", 0.0)))

        # Cross-section classification: EN 1993-1-1 §5.5 Table 5.2
        pure_major_bend = (n == 0.0 and mz == 0.0 and my > 0.0)
        if "I" in shape:
            cf_cls = _classify_outstand_comp(float(shape["I"]["flange"]), eps)
            cw_cls = (
                _classify_internal_bend(float(shape["I"]["web"]), eps)
                if pure_major_bend
                else _classify_internal_comp(float(shape["I"]["web"]), eps)
            )
            sec_class = max(cf_cls, cw_cls)
        elif "Rhs" in shape:
            cf_cls = _classify_internal_comp(float(shape["Rhs"]["flange"]), eps)
            cw_cls = (
                _classify_internal_bend(float(shape["Rhs"]["web"]), eps)
                if pure_major_bend
                else _classify_internal_comp(float(shape["Rhs"]["web"]), eps)
            )
            sec_class = max(cf_cls, cw_cls)
        elif "Chs" in shape:
            sec_class = _classify_chs(float(shape["Chs"]["dt"]), eps)
        else:
            raise ValueError(f"Unknown shape: {shape}")

        # Effective properties for Class 4 (EN 1993-1-5 §§4.2-4.4)
        strength_ratio = 1.0
        if sec_class == 4 and "Chs" in shape:
            radius_ratio = (shape["Chs"]["dt"] - 1) / 2
            q = {"A": 40, "B": 25, "C": 16}[member.get("quality", "C")]
            imperfection = (radius_ratio / q**2)**0.72
            limit = math.sqrt(1.55 / (1 + 1.91 * imperfection))
            slender = math.sqrt(fy * radius_ratio / 76230)
            if slender >= limit:
                reduction = 0.4 * (limit / slender)**2
            else:
                reduction = 1 - 0.6 * max(0, slender - 0.2) / (limit - 0.2)
            gamma = max(1.1, gm1)
            stress = max(0, n / area + my / wy_el + mz / wz_el)
            results.append({
                "station": st_idx, "name": "shell", "clause": "EN1993-1-6 8.5, D.1.2",
                "utilisation": stress * gamma / (fy * reduction),
            })
            strength_ratio = min(gm0, gm1) / gamma
            scale = reduction * strength_ratio
            a_use = area * scale if n >= 0 else area
            wy_sec = wy_stab = wy_el * scale
            wz_sec = wz_stab = wz_el * scale
        elif sec_class == 4:
            a_use, wy_sec, wz_sec = _class4_effective(shape, plates, area, iy, iz, eps)
            wy_stab = wy_sec
            wz_stab = wz_sec
        else:
            a_use = area
            # Section bending moduli: plastic if Class 1/2 and plastic supplied, else elastic
            if sec_class in (1, 2) and plastic is not None:
                wy_sec = float(plastic["wy"])
                wz_sec = float(plastic["wz"])
            else:
                wy_sec = wy_el
                wz_sec = wz_el
            # Stability moduli: README states "Member stability remains elastic"
            wy_stab = wy_el
            wz_stab = wz_el

        # Axial check: §6.2.3 (tension, n < 0) or §6.2.4 (compression, n >= 0)
        if n < 0.0:
            n_pl = area * fy / gm0
            if net is not None:
                n_u = 0.9 * float(net[0]) * float(net[1]) / gm2
                nr = min(n_pl, n_u)
            else:
                nr = n_pl
            u_ax = abs(n) / nr
            ax_clause = "EN1993-1-1 6.2.3"
        else:
            nr = a_use * fy / gm0
            u_ax = n / nr
            ax_clause = "EN1993-1-1 6.2.4"

        results.append({
            "station": st_idx,
            "name": "axial",
            "clause": ax_clause,
            "utilisation": u_ax,
            "values": {"class": float(sec_class), "nr": nr},
        })

        # Bending check: EN 1993-1-1 §6.2.5 Eqs. (6.13)-(6.15)
        my_rd = wy_sec * fy / gm0
        mz_rd = wz_sec * fy / gm0
        u_my = my / my_rd
        u_mz = mz / mz_rd
        results.append({
            "station": st_idx,
            "name": "bending",
            "clause": "EN1993-1-1 6.2.5",
            "utilisation": max(u_my, u_mz),
            "values": {"myrd": my_rd, "mzrd": mz_rd},
        })

        # Shear check: EN 1993-1-1 §6.2.6 Eq. (6.18)
        u_vy = vy / vpl_y
        u_vz = vz / vpl_z
        u_v = max(u_vy, u_vz)
        results.append({
            "station": st_idx,
            "name": "shear",
            "clause": "EN1993-1-1 6.2.6",
            "utilisation": u_v,
            "values": {"vy": vpl_y, "vz": vpl_z},
        })

        # Torsion check: EN 1993-1-1 §6.2.7 Eq. (6.26)
        u_t = 0.0
        if trd is not None and t_act > 0.0:
            u_t = t_act / trd
            results.append({
                "station": st_idx,
                "name": "torsion",
                "clause": "EN1993-1-1 6.2.7",
                "utilisation": u_t,
                "values": {"trd": trd},
            })

        # Shear reduction factor rho: EN 1993-1-1 §6.2.8 Eq. (6.29)
        rho = (2.0 * u_v - 1.0) ** 2 if u_v > 0.5 else 0.0

        # Combined section check: EN 1993-1-1 §6.2.9 / §6.2.10
        use_plastic = (
            sec_class in (1, 2)
            and plastic is not None
            and u_v <= 0.5
            and t_act == 0.0
        )
        if use_plastic:
            n_pl = area * fy / gm0
            n_ratio = abs(n) / n_pl
            if n_ratio >= 1.0:
                u_comb = n_ratio if (my == 0.0 and mz == 0.0) else float("inf")
            elif "I" in shape:
                a_w = min(float(plastic["a"]), 0.5)
                mny_rd = my_rd * min(1.0, (1.0 - n_ratio) / (1.0 - 0.5 * a_w))
                if n_ratio <= a_w:
                    mnz_rd = mz_rd
                else:
                    mnz_rd = mz_rd * (1.0 - ((n_ratio - a_w) / (1.0 - a_w)) ** 2)
                alpha_exp = 2.0
                beta_exp = max(5.0 * n_ratio, 1.0)
                term_y = (my / mny_rd) ** alpha_exp if my > 0.0 else 0.0
                term_z = (mz / mnz_rd) ** beta_exp if mz > 0.0 else 0.0
                u_comb = term_y + term_z
            elif "Rhs" in shape:
                a_w = min(float(plastic["a"]), 0.5)
                a_f = min(float(plastic["af"]), 0.5)
                mny_rd = my_rd * min(1.0, (1.0 - n_ratio) / (1.0 - 0.5 * a_w))
                mnz_rd = mz_rd * min(1.0, (1.0 - n_ratio) / (1.0 - 0.5 * a_f))
                denom = 1.0 - 1.13 * n_ratio * n_ratio
                exp = min(1.66 / denom, 6.0) if denom > 0.0 else 6.0
                term_y = (my / mny_rd) ** exp if my > 0.0 else 0.0
                term_z = (mz / mnz_rd) ** exp if mz > 0.0 else 0.0
                u_comb = term_y + term_z
            elif "Chs" in shape:
                # README: "CHS uses a linear axial reduction with resultant bending."
                m_res = math.hypot(my, mz)
                mn_rd = my_rd * (1.0 - n_ratio)
                u_comb = m_res / mn_rd if m_res > 0.0 else 0.0
            else:
                u_comb = u_ax + u_my + u_mz
        else:
            scale = 1.0 / (1.0 - rho) if rho < 1.0 else float("inf")
            u_comb = (u_ax + u_my + u_mz) * scale + u_t

        results.append({
            "station": st_idx,
            "name": "combined",
            "clause": "EN1993-1-1 6.2.9 / 6.2.10",
            "utilisation": u_comb,
            "values": {"rho": rho},
        })

        # Member stability checks apply when n > 0 (buckling/interaction) or my > 0 (LTB)
        # Flexural buckling: EN 1993-1-1 §6.3.1
        lam_y = math.sqrt(a_use / strength_ratio * fy / ncr_y)
        lam_z = math.sqrt(a_use / strength_ratio * fy / ncr_z)
        chi_y = _chi_flexural(lam_y, ay)
        chi_z = _chi_flexural(lam_z, az)
        nb_y = chi_y * a_use * fy / gm1
        nb_z = chi_z * a_use * fy / gm1
        if n > 0.0 or (n == 0.0 and not use_plastic):
            results.append({
                "station": st_idx,
                "name": "flexural",
                "clause": "EN1993-1-1 6.3.1",
                "utilisation": max(n / nb_y, n / nb_z) if n > 0.0 else 0.0,
                "values": {"chi_y": chi_y, "chi_z": chi_z, "lambda_y": lam_y, "lambda_z": lam_z, "ny": nb_y, "nz": nb_z},
            })

        # Lateral-torsional buckling: EN 1993-1-1 §6.3.2
        chi_lt = 1.0
        restrained = (lateral == "Restrained")
        if not restrained:
            mode = "General" if "General" in lateral else "Rolled"
            lcfg = lateral[mode]
            alpha_lt = float(lcfg["alpha"])
            crit = lcfg["critical"]
            if "Input" in crit:
                mcr = float(crit["Input"])
            else:
                mcr = _compute_mcr(crit["Computed"], iz)
            lam_lt = math.sqrt(wy_stab * fy / mcr)
            if mode == "General":
                chi_lt = _chi_lt_general(lam_lt, alpha_lt)
            else:
                chi_lt = _chi_lt_rolled(lam_lt, alpha_lt, lam_lt0, beta_lt)
            mb_rd = chi_lt * wy_stab * fy / gm1
            results.append({
                "station": st_idx,
                "name": "lateral",
                "clause": "EN1993-1-1 6.3.2",
                "utilisation": my / mb_rd,
                "values": {"chi_lt": chi_lt, "lambda": lam_lt, "mb": mb_rd, "mcr": mcr},
            })

        # Combined bending and axial compression: EN 1993-1-1 §6.3.3 Eqs. (6.61)-(6.62)
        if n > 0.0 or (n == 0.0 and not use_plastic):
            nrk_m1 = a_use * fy / gm1
            my_rk_m1 = wy_stab * fy / gm1
            mz_rk_m1 = wz_stab * fy / gm1
            ny_term = n / (chi_y * nrk_m1)
            nz_term = n / (chi_z * nrk_m1)
            my_term = my / (chi_lt * my_rk_m1)
            mz_term = mz / mz_rk_m1

            if "B" in method:
                cmy = float(method["B"]["cmy"])
                cmz = float(method["B"]["cmz"])
                cmlt = float(method["B"]["cmlt"])
                # Annex B Table B.1 / B.2 (elastic Class 3/4)
                kyy = cmy * (1.0 + 0.6 * min(lam_y, 1.0) * ny_term)
                kzz = cmz * (1.0 + 0.6 * min(lam_z, 1.0) * nz_term)
                kyz = kzz
                if restrained:
                    kzy = 0.8 * kyy
                else:
                    kzy = max(
                        1.0 - (0.05 * lam_z / (cmlt - 0.25)) * nz_term,
                        1.0 - (0.05 / (cmlt - 0.25)) * nz_term,
                    )
            elif "A" in method:
                cmy = float(method["A"]["cmy"])
                cmz = float(method["A"]["cmz"])
                cmlt = 1.0 if restrained else float(method["A"]["cmlt"])
                # Annex A Table A.1 (elastic Class 3/4, w_y = w_z = 1)
                mu_y = (1.0 - n / ncr_y) / (1.0 - chi_y * n / ncr_y)
                mu_z = (1.0 - n / ncr_z) / (1.0 - chi_z * n / ncr_z)
                kyy = cmy * cmlt * mu_y / (1.0 - n / ncr_y)
                kyz = cmz * mu_y / (1.0 - n / ncr_z)
                kzy = cmy * cmlt * mu_z / (1.0 - n / ncr_y)
                kzz = cmz * mu_z / (1.0 - n / ncr_z)
            else:
                raise ValueError(f"Unknown method: {method}")

            eq661 = ny_term + kyy * my_term + kyz * mz_term
            eq662 = nz_term + kzy * my_term + kzz * mz_term
            results.append({
                "station": st_idx,
                "name": "interaction y",
                "clause": "EN1993-1-1 (6.61)",
                "utilisation": eq661,
                "values": {"kyy": kyy, "kyz": kyz},
            })
            results.append({
                "station": st_idx,
                "name": "interaction z",
                "clause": "EN1993-1-1 (6.62)",
                "utilisation": eq662,
                "values": {"kzy": kzy, "kzz": kzz},
            })

    return {"checks": results}
