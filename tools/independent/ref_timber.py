"""Independent EN 1995-1-1:2004 (+ EN 338:2016 / EN 14080:2013) timber design reference."""

import math
from typing import Any, Dict

# Characteristic strengths and stiffnesses (MPa) from EN 338:2016 Table 1 (solid)
# and EN 14080:2013 Table 4 (glulam).
TIMBER_GRADES: Dict[str, Dict[str, Any]] = {
    "C16": {"kind": "solid", "fmk": 16.0, "ft0k": 8.5, "fc0k": 17.0, "fvk": 3.2, "e005": 5400.0},
    "C24": {"kind": "solid", "fmk": 24.0, "ft0k": 14.5, "fc0k": 21.0, "fvk": 4.0, "e005": 7400.0},
    "C30": {"kind": "solid", "fmk": 30.0, "ft0k": 19.0, "fc0k": 24.0, "fvk": 4.0, "e005": 8000.0},
    "GL24h": {"kind": "glulam", "fmk": 24.0, "ft0k": 19.2, "fc0k": 24.0, "fvk": 3.5, "e005": 9600.0},
    "GL28h": {"kind": "glulam", "fmk": 28.0, "ft0k": 22.3, "fc0k": 28.0, "fvk": 3.5, "e005": 10500.0},
    "GL32h": {"kind": "glulam", "fmk": 32.0, "ft0k": 25.6, "fc0k": 32.0, "fvk": 3.5, "e005": 11800.0},
}

# EN 1995-1-1:2004 Table 3.1: k_mod for solid timber and glued laminated timber
KMOD_TABLE: Dict[int, Dict[str, float]] = {
    1: {"Permanent": 0.60, "Long": 0.70, "Medium": 0.80, "Short": 0.90, "Instant": 1.10},
    2: {"Permanent": 0.60, "Long": 0.70, "Medium": 0.80, "Short": 0.90, "Instant": 1.10},
    3: {"Permanent": 0.50, "Long": 0.55, "Medium": 0.65, "Short": 0.70, "Instant": 0.90},
}

# EN 1995-1-1:2004 Table 3.2: k_def for solid timber and glued laminated timber
KDEF_TABLE: Dict[int, float] = {1: 0.60, 2: 0.80, 3: 2.00}

# EN 1995-1-1:2004 §6.1.6(2): redistribution factor for rectangular cross-sections
KM_RECT = 0.7


def _kc(lam_rel: float, beta_c: float) -> float:
    """EN 1995-1-1 §6.3.2 Eqs. (6.25)-(6.28): column instability factor k_c."""
    if lam_rel <= 0.3:
        return 1.0
    k = 0.5 * (1.0 + beta_c * (lam_rel - 0.3) + lam_rel * lam_rel)
    return 1.0 / (k + math.sqrt(k * k - lam_rel * lam_rel))


def _kcrit(lam_rel_m: float) -> float:
    """EN 1995-1-1 §6.3.3 Eq. (6.34): lateral-torsional buckling factor k_crit."""
    if lam_rel_m <= 0.75:
        return 1.0
    if lam_rel_m <= 1.4:
        return 1.56 - 0.75 * lam_rel_m
    return 1.0 / (lam_rel_m * lam_rel_m)


def check_timber(payload: Dict[str, Any], annex_override: Dict[str, Any] = None) -> Dict[str, Any]:
    """Evaluate all EN 1995-1-1 checks for a timber member across stations."""
    member = payload["member"]
    annex = dict(payload.get("annex") or {})
    if annex_override is not None:
        annex = dict(annex_override)

    # EN 1995-1-1 Table 2.3 and §6.1.7(2) recommended defaults
    gamma_solid = annex.get("solid", 1.3)
    gamma_glulam = annex.get("glulam", 1.25)
    kcr = annex.get("kcr", 0.67)

    b = float(member["b"])
    h = float(member["h"])
    ly = float(member["ly"])
    lz = float(member["lz"])
    lef = float(member["effective_lt"])
    grade_name = member["grade"]
    service = int(member["service"])
    duration = member["duration"]

    mat = TIMBER_GRADES[grade_name]
    is_solid = mat["kind"] == "solid"
    gamma_m = gamma_solid if is_solid else gamma_glulam
    kmod = KMOD_TABLE[service][duration]
    beta_c = 0.2 if is_solid else 0.1  # EN 1995-1-1 §6.3.2 Eq. (6.29)

    # EN 1995-1-1 §2.4.1 Eq. (2.17): design strengths (k_h = k_sys = 1.0)
    fmd = kmod * mat["fmk"] / gamma_m
    ft0d = kmod * mat["ft0k"] / gamma_m
    fc0d = kmod * mat["fc0k"] / gamma_m
    fvd = kmod * mat["fvk"] / gamma_m

    area = b * h
    wy = b * h * h / 6.0
    wz = h * b * b / 6.0
    iy_rad = h / math.sqrt(12.0)
    iz_rad = b / math.sqrt(12.0)

    # EN 1995-1-1 §6.3.2 Eqs. (6.21)-(6.22): relative slendernesses
    lam_rel_y = (ly / iy_rad) / math.pi * math.sqrt(mat["fc0k"] / mat["e005"])
    lam_rel_z = (lz / iz_rad) / math.pi * math.sqrt(mat["fc0k"] / mat["e005"])
    kcy = _kc(lam_rel_y, beta_c)
    kcz = _kc(lam_rel_z, beta_c)

    # EN 1995-1-1 §6.3.3 Eqs. (6.30), (6.32), (6.34): lateral-torsional buckling
    sigma_m_crit = 0.78 * b * b * mat["e005"] / (h * lef)
    lam_rel_m = math.sqrt(mat["fmk"] / sigma_m_crit)
    kcrit = _kcrit(lam_rel_m)

    # Resistances
    vrd = (2.0 / 3.0) * kcr * area * fvd  # EN 1995-1-1 §6.1.7 Eq. (6.13) + (6.13a)
    myrd = wy * fmd
    mzrd = wz * fmd

    results = []

    for st_idx, act in enumerate(payload["actions"]):
        # Optional final deflection check: EN 1995-1-1 §2.2.3 Eqs. (2.2)-(2.4) / §7.2
        if member.get("deflection") is not None:
            defl = member["deflection"]
            kdef = KDEF_TABLE[service]
            u_fin = (
                float(defl["permanent"]) * (1.0 + kdef)
                + float(defl["variable"]) * (1.0 + float(defl["psi2"]) * kdef)
            )
            u_lim = float(defl["limit"])
            results.append({
                "station": st_idx,
                "name": "final deflection",
                "clause": "EN1995-1-1 2.2.3 / 7.2",
                "utilisation": u_fin / u_lim,
                "values": {"final": u_fin, "kdef": kdef, "limit": u_lim},
            })
        n = float(act.get("n", 0.0))
        vy = float(act.get("vy", 0.0))
        vz = float(act.get("vz", 0.0))
        my = abs(float(act.get("my", 0.0)))
        mz = abs(float(act.get("mz", 0.0)))

        # Material row (informational)
        results.append({
            "station": st_idx,
            "name": "material",
            "clause": "EN1995-1-1 2.4.1",
            "utilisation": 0.0,
            "values": {"gamma": gamma_m, "kmod": kmod},
        })

        # Shear: EN 1995-1-1 §6.1.7 Eq. (6.13)
        # Biaxial shear vector magnitude vs component max:
        # Standard §6.1.7 states tau_d <= f_v,d; orthogonal components in rectangular
        # section peak at neutral axes (Vz peaks at y-axis, Vy at z-axis; at center both peak).
        u_shear = math.hypot(vy, vz) / vrd
        results.append({
            "station": st_idx,
            "name": "shear",
            "clause": "EN1995-1-1 6.1.7",
            "utilisation": u_shear,
            "values": {"vrd": vrd},
        })

        # Axial parallel to grain: §6.1.2 (tension, n < 0) or §6.1.4 (compression, n >= 0)
        if n < 0.0:
            nrd = area * ft0d
            u_ax = abs(n) / nrd
        else:
            nrd = area * fc0d
            u_ax = n / nrd
        results.append({
            "station": st_idx,
            "name": "parallel",
            "clause": "EN1995-1-1 6.1.2 / 6.1.4",
            "utilisation": u_ax,
            "values": {"nrd": nrd},
        })

        # Bending: EN 1995-1-1 §6.1.6 Eqs. (6.11)-(6.12)
        umy = my / myrd
        umz = mz / mzrd
        u_bend = max(umy + KM_RECT * umz, KM_RECT * umy + umz)
        results.append({
            "station": st_idx,
            "name": "bending",
            "clause": "EN1995-1-1 6.1.6",
            "utilisation": u_bend,
            "values": {"myrd": myrd, "mzrd": mzrd},
        })

        # Combined bending and axial: §6.2.3 (tension) / §6.2.4 (compression)
        if n < 0.0:
            ax_term = u_ax  # Eqs. (6.17)-(6.18)
        else:
            ax_term = u_ax * u_ax  # Eqs. (6.19)-(6.20)
        u_comb = ax_term + u_bend
        results.append({
            "station": st_idx,
            "name": "combined",
            "clause": "EN1995-1-1 6.2.3 / 6.2.4",
            "utilisation": u_comb,
            "values": {"axial": ax_term},
        })

        # Column buckling: EN 1995-1-1 §6.3.2 Eqs. (6.23)-(6.24)
        # Per §6.3.2(2), when both lambda_rel_y <= 0.3 and lambda_rel_z <= 0.3,
        # buckling does not govern and §6.2.4 applies instead.
        if lam_rel_y > 0.3 or lam_rel_z > 0.3:
            if n > 0.0:
                u_buck_y = (n / (kcy * area * fc0d)) + umy + KM_RECT * umz
                u_buck_z = (n / (kcz * area * fc0d)) + KM_RECT * umy + umz
                u_buck = max(u_buck_y, u_buck_z)
            else:
                u_buck = u_bend
            results.append({
                "station": st_idx,
                "name": "buckling",
                "clause": "EN1995-1-1 6.3.2",
                "utilisation": u_buck,
                "values": {"kcy": kcy, "kcz": kcz, "ly": lam_rel_y, "lz": lam_rel_z},
            })

        # Lateral-torsional buckling: EN 1995-1-1 §6.3.3 Eqs. (6.33) and (6.35)
        u_lt_bend = umy / kcrit
        if n > 0.0:
            # Eq. (6.35): (sigma_m,d / (k_crit * f_m,d))^2 + sigma_c,0,d / (k_c,z * f_c,0,d) <= 1
            u_lt = max(u_lt_bend, u_lt_bend * u_lt_bend + (n / (kcz * area * fc0d)))
        else:
            u_lt = u_lt_bend
        results.append({
            "station": st_idx,
            "name": "lateral",
            "clause": "EN1995-1-1 6.3.3",
            "utilisation": u_lt,
            "values": {"kcrit": kcrit, "lambda": lam_rel_m},
        })

    return {"checks": results}
