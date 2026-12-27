#!/usr/bin/env python3
"""Independent validation harness for aich-codecheck via its public JSON CLI.

Runs parametric grids, boundary cases, national annex overrides, error checks,
and 18 published worked examples across EN 1993-1-1, EN 1992-1-1, and EN 1995-1-1.
"""

import argparse
import json
import math
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

THIS_DIR = Path(__file__).resolve().parent
if str(THIS_DIR) not in sys.path:
    sys.path.insert(0, str(THIS_DIR))

from cli_runner import find_binary, run_cli
from comparison import changed
from parabola import compare_columns
from ref_concrete import check_concrete
from ref_steel import check_steel
from ref_timber import check_timber
from worked_examples import get_worked_examples

REF_DISPATCH = {
    "steel": check_steel,
    "concrete": check_concrete,
    "timber": check_timber,
}


def make_i_sharp(flange: float, web: float, tf: float, tw: float) -> Dict[str, Any]:
    """Sharp-cornered doubly symmetric I-section properties consistent with plate ratios."""
    cf = flange * tf
    cw = web * tw
    b = 2.0 * cf + tw
    h = cw + 2.0 * tf
    area = 2.0 * b * tf + cw * tw
    iy = b * (h ** 3) / 12.0 - (b - tw) * (cw ** 3) / 12.0
    iz = 2.0 * tf * (b ** 3) / 12.0 + cw * (tw ** 3) / 12.0
    wy = iy / (0.5 * h)
    wz = iz / (0.5 * b)
    avy = 2.0 * b * tf
    avz = cw * tw
    return {
        "shape": {"I": {"flange": flange, "web": web}},
        "plates": {"tf": tf, "tw": tw},
        "area": area,
        "iy": iy,
        "iz": iz,
        "wy": wy,
        "wz": wz,
        "avy": avy,
        "avz": avz,
    }


def make_rhs_sharp(flange: float, web: float, tf: float, tw: float) -> Dict[str, Any]:
    """Sharp-cornered RHS properties consistent with plate ratios."""
    cf = flange * tf
    cw = web * tw
    b = cf + 2.0 * tw
    h = cw + 2.0 * tf
    area = b * h - cf * cw
    iy = (b * (h ** 3) - cf * (cw ** 3)) / 12.0
    iz = (h * (b ** 3) - cw * (cf ** 3)) / 12.0
    wy = iy / (0.5 * h)
    wz = iz / (0.5 * b)
    avy = area * b / (b + h)
    avz = area * h / (b + h)
    wt = 2.0 * (b - tw) * (h - tf) * min(tf, tw)
    return {
        "shape": {"Rhs": {"flange": flange, "web": web}},
        "plates": {"tf": tf, "tw": tw},
        "area": area,
        "iy": iy,
        "iz": iz,
        "wy": wy,
        "wz": wz,
        "avy": avy,
        "avz": avz,
        "wt": wt,
    }


def build_steel_cases() -> List[Dict[str, Any]]:
    cases: List[Dict[str, Any]] = []

    def add(cid: str, payload: Dict[str, Any], annex_file: Optional[Dict[str, Any]] = None) -> None:
        cases.append({"id": cid, "code": "steel", "payload": payload, "annex_file": annex_file})

    # 1. Section classification & tension/compression/bending/shear/plastic/elastic across I, RHS, CHS
    # I-section across classes 1, 2, 3, 4 (S235 and S355)
    for fy in (235.0, 355.0):
        eps = math.sqrt(235.0 / fy)
        for cls_name, fl, wb, need_plates in [
            ("c1", 8.0 * eps, 30.0 * eps, False),
            ("c2", 9.5 * eps, 36.0 * eps, False),
            ("c3", 12.0 * eps, 40.0 * eps, False),
            ("c3_webbend", 8.0 * eps, 60.0 * eps, False),
            ("c4", 16.0 * eps, 55.0 * eps, True),
        ]:
            sec = make_i_sharp(fl, wb, 10.0, 6.0)
            mem: Dict[str, Any] = {
                "code": "steel",
                "shape": sec["shape"],
                "area": sec["area"],
                "iy": sec["iy"],
                "iz": sec["iz"],
                "wy": sec["wy"],
                "wz": sec["wz"],
                "avy": sec["avy"],
                "avz": sec["avz"],
                "fy": fy,
                "lengths": [4000.0, 4000.0],
                "alpha": [0.21, 0.34],
                "lateral": "Restrained",
                "method": {"B": {"cmy": 0.9, "cmz": 0.9, "cmlt": 0.9}},
            }
            if need_plates:
                mem["plates"] = sec["plates"]
            elif cls_name in ("c1", "c2"):
                mem["plastic"] = {"wy": sec["wy"] * 1.14, "wz": sec["wz"] * 1.5, "a": 0.35}
            if cls_name == "c3_webbend":
                actions = [{"my": 0.4 * sec["wy"] * fy}]
            elif cls_name in ("c1", "c2"):
                actions = [
                    {"n": -0.4 * sec["area"] * fy},
                    {"n": 0.3 * sec["area"] * fy},
                    {"my": 0.4 * sec["wy"] * fy},
                    {"n": 0.25 * sec["area"] * fy, "my": 0.25 * sec["wy"] * fy, "mz": 0.15 * sec["wz"] * fy},
                ]
            else:
                actions = [
                    {"n": -0.4 * sec["area"] * fy},
                    {"n": 0.3 * sec["area"] * fy},
                    {"my": 0.4 * sec["wy"] * fy},
                    {"n": 0.25 * sec["area"] * fy, "my": 0.25 * sec["wy"] * fy, "mz": 0.15 * sec["wz"] * fy},
                    {"my": 0.3 * sec["wy"] * fy, "vz": 0.65 * sec["avz"] * fy / math.sqrt(3.0)},
                ]
            add(f"steel_I_{int(fy)}_{cls_name}", {"member": mem, "actions": actions})
            if cls_name == "c1":
                mem_el = dict(mem)
                mem_el.pop("plastic", None)
                add(f"steel_I_{int(fy)}_c1_highshear", {
                    "member": mem_el,
                    "actions": [{"my": 0.3 * sec["wy"] * fy, "vz": 0.65 * sec["avz"] * fy / math.sqrt(3.0)}],
                })

    # 2. Tension with net section (gross governs vs net governs)
    base_i = make_i_sharp(8.0, 30.0, 10.0, 6.0)
    for tag, net_pair in [("net_governs", [base_i["area"] * 0.72, 360.0]), ("gross_governs", [base_i["area"] * 0.95, 510.0])]:
        mem = {
            "code": "steel",
            "shape": base_i["shape"],
            "area": base_i["area"],
            "iy": base_i["iy"],
            "iz": base_i["iz"],
            "wy": base_i["wy"],
            "wz": base_i["wz"],
            "avy": base_i["avy"],
            "avz": base_i["avz"],
            "fy": 235.0,
            "net": net_pair,
            "lengths": [3000.0, 3000.0],
            "alpha": [0.21, 0.34],
            "lateral": "Restrained",
            "method": {"B": {"cmy": 1.0, "cmz": 1.0, "cmlt": 1.0}},
        }
        add(f"steel_tension_{tag}", {"member": mem, "actions": [{"n": -600000.0}]})

    # 3. RHS across classes 1, 2, 3, 4 with plastic, torsion, high shear
    for cls_name, fl, wb, need_plates in [
        ("c1", 20.0, 25.0, False),
        ("c2", 35.0, 36.0, False),
        ("c3", 40.0, 40.0, False),
        ("c4", 50.0, 60.0, True),
    ]:
        sec = make_rhs_sharp(fl, wb, 8.0, 8.0)
        mem = {
            "code": "steel",
            "shape": sec["shape"],
            "area": sec["area"],
            "iy": sec["iy"],
            "iz": sec["iz"],
            "wy": sec["wy"],
            "wz": sec["wz"],
            "avy": sec["avy"],
            "avz": sec["avz"],
            "fy": 235.0,
            "wt": sec["wt"],
            "lengths": [3500.0, 3500.0],
            "alpha": [0.21, 0.21],
            "lateral": "Restrained",
            "method": {"B": {"cmy": 0.9, "cmz": 0.9, "cmlt": 1.0}},
        }
        if need_plates:
            mem["plates"] = sec["plates"]
            actions = [
                {"n": 0.3 * sec["area"] * 235.0, "my": 0.2 * sec["wy"] * 235.0, "mz": 0.15 * sec["wz"] * 235.0},
                {"my": 0.25 * sec["wy"] * 235.0, "t": 0.3 * sec["wt"] * 235.0 / math.sqrt(3.0)},
                {"n": 0.2 * sec["area"] * 235.0, "my": 0.2 * sec["wy"] * 235.0, "vz": 0.7 * sec["avz"] * 235.0 / math.sqrt(3.0), "t": 0.2 * sec["wt"] * 235.0 / math.sqrt(3.0)},
            ]
        elif cls_name in ("c1", "c2"):
            mem["plastic"] = {"wy": sec["wy"] * 1.18, "wz": sec["wz"] * 1.18, "a": 0.42, "af": 0.38}
            actions = [
                {"n": 0.3 * sec["area"] * 235.0, "my": 0.2 * sec["wy"] * 235.0, "mz": 0.15 * sec["wz"] * 235.0},
            ]
            mem_el = dict(mem)
            mem_el.pop("plastic", None)
            add(f"steel_RHS_{cls_name}_torsion", {"member": mem_el, "actions": [
                {"my": 0.25 * sec["wy"] * 235.0, "t": 0.3 * sec["wt"] * 235.0 / math.sqrt(3.0)},
                {"n": 0.2 * sec["area"] * 235.0, "my": 0.2 * sec["wy"] * 235.0, "vz": 0.7 * sec["avz"] * 235.0 / math.sqrt(3.0), "t": 0.2 * sec["wt"] * 235.0 / math.sqrt(3.0)},
            ]})
        else:
            actions = [
                {"n": 0.3 * sec["area"] * 235.0, "my": 0.2 * sec["wy"] * 235.0, "mz": 0.15 * sec["wz"] * 235.0},
                {"my": 0.25 * sec["wy"] * 235.0, "t": 0.3 * sec["wt"] * 235.0 / math.sqrt(3.0)},
            ]
        add(f"steel_RHS_{cls_name}", {"member": mem, "actions": actions})

    # 4. CHS across classes 1, 2, 3 with plastic, torsion, Method A
    for cls_name, dt in [("c1", 30.0), ("c2", 60.0), ("c3", 80.0)]:
        d_out = 200.0
        t_wall = d_out / dt
        d_in = d_out - 2.0 * t_wall
        area = math.pi * (d_out ** 2 - d_in ** 2) / 4.0
        inertia = math.pi * (d_out ** 4 - d_in ** 4) / 64.0
        w_el = inertia / (0.5 * d_out)
        w_pl = (d_out ** 3 - d_in ** 3) / 6.0
        av = 2.0 * area / math.pi
        wt = 2.0 * inertia / (0.5 * d_out)
        mem = {
            "code": "steel",
            "shape": {"Chs": {"dt": dt}},
            "area": area,
            "iy": inertia,
            "iz": inertia,
            "wy": w_el,
            "wz": w_el,
            "avy": av,
            "avz": av,
            "fy": 235.0,
            "wt": wt,
            "lengths": [4000.0, 4000.0],
            "alpha": [0.21, 0.21],
            "lateral": "Restrained",
            "method": {"A": {"cmy": 0.9, "cmz": 0.9, "cmlt": 1.0}},
        }
        if cls_name in ("c1", "c2"):
            mem["plastic"] = {"wy": w_pl, "wz": w_pl}
            add(f"steel_CHS_{cls_name}", {"member": mem, "actions": [
                {"n": 0.35 * area * 235.0, "my": 0.25 * w_el * 235.0, "mz": 0.2 * w_el * 235.0},
            ]})
            mem_el = dict(mem)
            mem_el.pop("plastic", None)
            add(f"steel_CHS_{cls_name}_torsion", {"member": mem_el, "actions": [
                {"my": 0.3 * w_el * 235.0, "t": 0.25 * wt * 235.0 / math.sqrt(3.0)},
            ]})
        else:
            add(f"steel_CHS_{cls_name}", {"member": mem, "actions": [
                {"n": 0.35 * area * 235.0, "my": 0.25 * w_el * 235.0, "mz": 0.2 * w_el * 235.0},
                {"my": 0.3 * w_el * 235.0, "t": 0.25 * wt * 235.0 / math.sqrt(3.0)},
            ]})

    # 5. All 5 buckling curves (a0, a, b, c, d) from stocky to slender
    for cname, alpha_val in [("a0", 0.13), ("a", 0.21), ("b", 0.34), ("c", 0.49), ("d", 0.76)]:
        for l_tag, length in [("stocky", 500.0), ("mid", 3500.0), ("slender", 8500.0)]:
            mem = {
                "code": "steel",
                "shape": {"I": {"flange": 7.0, "web": 25.0}},
                "area": 6000.0,
                "iy": 80000000.0,
                "iz": 10000000.0,
                "wy": 533333.0,
                "wz": 133333.0,
                "avy": 3500.0,
                "avz": 2000.0,
                "fy": 355.0,
                "lengths": [length, length],
                "alpha": [alpha_val, alpha_val],
                "lateral": "Restrained",
                "method": {"B": {"cmy": 1.0, "cmz": 1.0, "cmlt": 1.0}},
            }
            add(f"steel_buckling_{cname}_{l_tag}", {"member": mem, "actions": [{"n": 500000.0}]})

    # 6. LTB General and Rolled, Input and Computed (UniformMoment, Distributed, Midpoint, zg -, 0, +, k/kw)
    ltb_configs = [
        ("gen_input", {"General": {"alpha": 0.34, "critical": {"Input": 150000000.0}}}),
        ("rol_input_stocky", {"Rolled": {"alpha": 0.34, "critical": {"Input": 2000000000.0}}}),
        ("rol_input_slender", {"Rolled": {"alpha": 0.49, "critical": {"Input": 120000000.0}}}),
        ("gen_unif_kkw", {"General": {"alpha": 0.49, "critical": {"Computed": {"length": 6000.0, "k": 0.7, "kw": 0.5, "it": 200000.0, "iw": 1.2e11, "load": "UniformMoment"}}}}),
        ("gen_udl_top", {"General": {"alpha": 0.34, "critical": {"Computed": {"length": 6000.0, "k": 1.0, "kw": 1.0, "it": 200000.0, "iw": 1.2e11, "load": {"Distributed": 150.0}}}}}),
        ("gen_udl_bot", {"General": {"alpha": 0.34, "critical": {"Computed": {"length": 6000.0, "k": 1.0, "kw": 1.0, "it": 200000.0, "iw": 1.2e11, "load": {"Distributed": -150.0}}}}}),
        ("rol_mid_0", {"Rolled": {"alpha": 0.34, "critical": {"Computed": {"length": 5000.0, "k": 1.0, "kw": 1.0, "it": 200000.0, "iw": 1.2e11, "load": {"Midpoint": 0.0}}}}}),
        ("rol_mid_top", {"Rolled": {"alpha": 0.49, "critical": {"Computed": {"length": 5000.0, "k": 1.0, "kw": 1.0, "it": 200000.0, "iw": 1.2e11, "load": {"Midpoint": 150.0}}}}}),
    ]
    for ltag, lcfg in ltb_configs:
        for mtag, mcfg in [
            ("B", {"B": {"cmy": 0.85, "cmz": 0.9, "cmlt": 0.85}}),
            ("A", {"A": {"cmy": 0.85, "cmz": 0.9, "cmlt": 0.85}}),
        ]:
            mem = {
                "code": "steel",
                "shape": {"I": {"flange": 6.5, "web": 28.0}},
                "area": 5381.0,
                "iy": 83560000.0,
                "iz": 6038000.0,
                "wy": 557100.0,
                "wz": 80500.0,
                "avy": 3210.0,
                "avz": 2568.0,
                "fy": 355.0,
                "lengths": [5000.0, 5000.0],
                "alpha": [0.21, 0.34],
                "lateral": lcfg,
                "method": mcfg,
            }
            add(f"steel_ltb_{ltag}_{mtag}", {"member": mem, "actions": [
                {"my": 90000000.0},
                {"n": 400000.0, "my": 60000000.0, "mz": 10000000.0},
            ]})

    for key, params in [
        ("C1", {"factor": 1.127, "c2": 0.454, "zg": 150}),
        ("Stations", {"c2": 0.454, "zg": 150}),
    ]:
        comp = {"length": 6000, "it": 200000, "iw": 1.2e11, "load": {key: params}}
        lateral = {"General": {"alpha": 0.34, "critical": {"Computed": comp}}}
        actions = [{"my": m * 1e6} for m in (0, 30, 40, 30, 0)]
        add(f"steel_height_{key}", {"member": dict(mem, lateral=lateral), "actions": actions})

    for d, t, quality in [(101.6, 1.2, "A"), (168.3, 2, "C")]:
        area = math.pi * t * (d - t)
        inertia = math.pi * (d**4 - (d - 2*t)**4) / 64
        modulus = 2 * inertia / d
        uniform = {"A": {"cmy": 1, "cmz": 1, "cmlt": 1}}
        tube = dict(mem, method=uniform, shape={"Chs": {"dt": d/t}}, quality=quality, area=area,
                    iy=inertia, iz=inertia, wy=modulus, wz=modulus, lengths=[3000, 3000],
                    lateral="Restrained", avy=area/2, avz=area/2)
        add(f"steel_shell_{quality}", {"member": tube, "actions": [{"n": 40000, "my": 1e6}]})

    # 7. Boundary cases: exact class limits, shear 0.5, lam=0.2, plastic n_ratio > a_w
    eps355 = math.sqrt(235.0 / 355.0)
    for tag, fl, wb in [
        ("c1_exact", 9.0 * eps355, 33.0 * eps355),
        ("c2_exact", 10.0 * eps355, 38.0 * eps355),
        ("c3_exact", 14.0 * eps355, 42.0 * eps355),
        ("web_bend_c1", 8.0 * eps355, 72.0 * eps355),
        ("web_bend_c2", 8.0 * eps355, 83.0 * eps355),
        ("web_bend_c3", 8.0 * eps355, 124.0 * eps355),
    ]:
        sec = make_i_sharp(fl, wb, 10.0, 6.0)
        mem = {
            "code": "steel",
            "shape": sec["shape"],
            "area": sec["area"],
            "iy": sec["iy"],
            "iz": sec["iz"],
            "wy": sec["wy"],
            "wz": sec["wz"],
            "avy": sec["avy"],
            "avz": sec["avz"],
            "fy": 355.0,
            "lengths": [3000.0, 3000.0],
            "alpha": [0.21, 0.34],
            "lateral": "Restrained",
            "method": {"B": {"cmy": 1.0, "cmz": 1.0, "cmlt": 1.0}},
        }
        add(f"steel_bnd_{tag}", {"member": mem, "actions": [{"my": 50000000.0}]})

    # High axial ratio plastic I-section (n_ratio > a_w) and exact shear u_v = 0.5
    sec_p = make_i_sharp(7.0, 25.0, 10.0, 6.0)
    mem_p = {
        "code": "steel",
        "shape": sec_p["shape"],
        "area": sec_p["area"],
        "iy": sec_p["iy"],
        "iz": sec_p["iz"],
        "wy": sec_p["wy"],
        "wz": sec_p["wz"],
        "avy": sec_p["avy"],
        "avz": sec_p["avz"],
        "fy": 235.0,
        "plastic": {"wy": sec_p["wy"] * 1.15, "wz": sec_p["wz"] * 1.5, "a": 0.3},
        "lengths": [2000.0, 2000.0],
        "alpha": [0.21, 0.34],
        "lateral": "Restrained",
        "method": {"B": {"cmy": 1.0, "cmz": 1.0, "cmlt": 1.0}},
    }
    vpl_z = sec_p["avz"] * 235.0 / math.sqrt(3.0)
    add("steel_bnd_plastic_high_n_and_v05", {
        "member": mem_p,
        "actions": [
            {"n": 0.65 * sec_p["area"] * 235.0, "my": 0.1 * sec_p["wy"] * 235.0, "mz": 0.1 * sec_p["wz"] * 235.0, "vz": 0.5 * vpl_z},
        ],
    })
    mem_p_el = dict(mem_p)
    mem_p_el.pop("plastic", None)
    add("steel_bnd_elastic_v051", {
        "member": mem_p_el,
        "actions": [
            {"n": 0.65 * sec_p["area"] * 235.0, "my": 0.1 * sec_p["wy"] * 235.0, "mz": 0.1 * sec_p["wz"] * 235.0, "vz": 0.51 * vpl_z},
        ],
    })
    add("steel_bnd_plastic_tension_biaxial", {
        "member": mem_p,
        "actions": [
            {"n": -0.45 * sec_p["area"] * 235.0, "my": 0.3 * sec_p["wy"] * 235.0, "mz": 0.15 * sec_p["wz"] * 235.0},
        ],
    })
    # Rolled LTB where 1 / lambda_LT^2 cap governs (lambda_LT = 1.5, alpha_LT = 0.21)
    add("steel_bnd_rolled_ltb_cap", {
        "member": {
            "code": "steel", "shape": {"I": {"flange": 6.0, "web": 25.0}},
            "area": 5381.0, "iy": 83560000.0, "iz": 6038000.0, "wy": 557100.0, "wz": 80500.0,
            "avy": 3210.0, "avz": 2568.0, "fy": 355.0, "lengths": [5000.0, 5000.0], "alpha": [0.21, 0.34],
            "lateral": {"Rolled": {"alpha": 0.21, "critical": {"Input": 557100.0 * 355.0 / (1.5 ** 2)}}},
            "method": {"B": {"cmy": 1.0, "cmz": 1.0, "cmlt": 1.0}},
        },
        "actions": [{"my": 50000000.0}],
    })

    # 8. Annex overrides (inline and separate file)
    mem_ax = {
        "code": "steel",
        "shape": {"I": {"flange": 7.0, "web": 25.0}},
        "area": 5381.0,
        "iy": 83560000.0,
        "iz": 6038000.0,
        "wy": 557100.0,
        "wz": 80500.0,
        "avy": 3210.0,
        "avz": 2568.0,
        "fy": 355.0,
        "net": [4200.0, 490.0],
        "lengths": [5000.0, 5000.0],
        "alpha": [0.21, 0.34],
        "lateral": {"Rolled": {"alpha": 0.34, "critical": {"Input": 180000000.0}}},
        "method": {"B": {"cmy": 0.9, "cmz": 0.9, "cmlt": 0.9}},
    }
    annex_s = {"m0": 1.05, "m1": 1.1, "m2": 1.35, "beta_lt": 1.0, "lambda_lt0": 0.2}
    add("steel_annex_inline", {"annex": annex_s, "member": mem_ax, "actions": [{"n": -900000.0}, {"n": 500000.0, "my": 80000000.0}]})
    add("steel_annex_file", {"annex": {"m0": 1.2}, "member": mem_ax, "actions": [{"n": 500000.0, "my": 80000000.0}]}, annex_file=annex_s)

    return cases


def build_concrete_cases() -> List[Dict[str, Any]]:
    cases: List[Dict[str, Any]] = []

    def add(cid: str, payload: Dict[str, Any], annex_file: Optional[Dict[str, Any]] = None) -> None:
        cases.append({"id": cid, "code": "concrete", "payload": payload, "annex_file": annex_file})

    # 1. C20 to C50 beams: singly & doubly reinforced, no links & with links, positive & negative My
    for fck in (20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0):
        mem = {
            "code": "concrete",
            "b": 300.0,
            "h": 500.0,
            "d": 450.0,
            "fck": fck,
            "fyk": 500.0,
            "bars": [
                [-100.0, -200.0, 600.0],
                [100.0, -200.0, 600.0],
                [-100.0, 200.0, 300.0],
                [100.0, 200.0, 300.0],
            ],
        }
        add(f"conc_beam_nolinks_C{int(fck)}", {"member": mem, "actions": [
            {"my": 160000000.0, "vz": 80000.0},
            {"my": 120000000.0, "n": 250000.0, "vz": 90000.0},
            {"my": 100000000.0, "n": -150000.0, "vz": 60000.0},
        ]})

    # 2. Reverse bending (my < 0) and singly reinforced
    mem_rev = {
        "code": "concrete",
        "b": 300.0,
        "h": 500.0,
        "d": 450.0,
        "fck": 30.0,
        "fyk": 500.0,
        "bars": [
            [-100.0, -200.0, 400.0],
            [100.0, -200.0, 400.0],
            [-100.0, 200.0, 600.0],
            [100.0, 200.0, 600.0],
        ],
    }
    add("conc_beam_reverse_my", {"member": mem_rev, "actions": [{"my": -140000000.0, "vz": 70000.0}]})

    # 3. Linked shear across cot values (1.0, 1.5, 2.0, 2.5) and alpha_cw regimes
    for cot in (1.0, 1.5, 2.5):
        mem_l = {
            "code": "concrete",
            "b": 300.0,
            "h": 500.0,
            "d": 450.0,
            "fck": 30.0,
            "fyk": 500.0,
            "bars": [
                [-100.0, -200.0, 800.0],
                [100.0, -200.0, 800.0],
                [-100.0, 200.0, 800.0],
                [100.0, 200.0, 800.0],
            ],
            "links": {"area_per_mm": 1.2, "cot": cot},
        }
        # fcd = 20 MPa, Ac = 150000 mm2 => fcd*Ac = 3,000,000 N
        add(f"conc_linked_cot{cot}", {"member": mem_l, "actions": [
            {"vz": 300000.0, "my": 100000000.0, "n": -200000.0},   # sigma_cp < 0
            {"vz": 300000.0, "my": 100000000.0, "n": 450000.0},    # 0.15 fcd
            {"vz": 300000.0, "my": 100000000.0, "n": 1100000.0},   # 0.367 fcd
            {"vz": 300000.0, "my": 100000000.0, "n": 2100000.0},   # 0.70 fcd
        ]})

    # 4. Reinforcement at limits (near min and near 4% max, beam & column)
    for tag, bar_a in [("near_min", 105.0), ("near_max", 2900.0)]:
        mem_lim = {
            "code": "concrete",
            "b": 300.0,
            "h": 500.0,
            "d": 450.0,
            "fck": 30.0,
            "fyk": 500.0,
            "bars": [[-100.0, -200.0, bar_a], [100.0, -200.0, bar_a]],
        }
        add(f"conc_reinf_beam_{tag}", {"member": mem_lim, "actions": [{"my": 40000000.0, "vz": 40000.0}]})

    # 5. Shear without links boundary: d < 200 (k capped at 2.0), rho_l > 0.02 (capped), sigma_cp > 0.2 fcd (capped)
    mem_sh = {
        "code": "concrete",
        "b": 250.0,
        "h": 220.0,
        "d": 180.0,
        "fck": 25.0,
        "fyk": 500.0,
        "bars": [
            [-80.0, -70.0, 550.0],
            [80.0, -70.0, 550.0],
            [-80.0, 70.0, 550.0],
            [80.0, 70.0, 550.0],
        ],
    }
    add("conc_shear_caps", {"member": mem_sh, "actions": [
        {"n": 400000.0, "vz": 60000.0, "my": 10000000.0},
    ]})

    # 6. Columns: stocky & slender, uniaxial & biaxial, varying creep & rm, pure axial, negative moments
    for tag, lengths, creep, rm, acts in [
        ("stocky", [2400.0, 2400.0], 1.0, 0.5, [{"n": 1000000.0, "my": 20000000.0}, {"n": 1000000.0, "my": 5000000.0}]),
        ("slender_uni", [6000.0, 4000.0], 2.0, 1.0, [{"n": 1100000.0, "my": 50000000.0}]),
        ("slender_bi_q1", [5500.0, 5000.0], 1.5, 0.7, [{"n": 1000000.0, "my": 40000000.0, "mz": 25000000.0}]),
        ("slender_bi_q3", [5500.0, 5000.0], 1.5, -0.5, [{"n": 900000.0, "my": -35000000.0, "mz": -20000000.0}]),
        ("high_n", [4000.0, 4000.0], 1.2, 1.0, [{"n": 2400000.0, "my": 15000000.0}]),
        ("pure_tension", [3000.0, 3000.0], 1.0, 1.0, [{"n": -400000.0, "my": 20000000.0}]),
    ]:
        mem_c = {
            "code": "concrete",
            "b": 300.0,
            "h": 400.0,
            "d": 350.0,
            "fck": 30.0,
            "fyk": 500.0,
            "bars": [
                [-100.0, -150.0, 490.87],
                [100.0, -150.0, 490.87],
                [-100.0, 150.0, 490.87],
                [100.0, 150.0, 490.87],
            ],
            "column": {"lengths": lengths, "creep": creep, "rm": rm, "dz": 250.0},
        }
        add(f"conc_col_{tag}", {"member": mem_c, "actions": acts})

        if tag == "slender_uni":
            tall = dict(mem_c, column=dict(mem_c["column"], height=6250))
            add("conc_col_height", {"member": tall, "actions": acts})

    # Pivot C (x > h, entire section in compression) and very slender column (beta < 0 -> k_phi = 1.0)
    add("conc_pivot_c_full_comp", {
        "member": {
            "code": "concrete", "b": 300.0, "h": 400.0, "d": 350.0, "fck": 30.0, "fyk": 500.0,
            "bars": [[-100.0, -150.0, 500.0], [100.0, -150.0, 500.0], [-100.0, 150.0, 500.0], [100.0, 150.0, 500.0]],
        },
        "actions": [{"n": 2900000.0, "my": 20000000.0}],
    })
    add("conc_col_very_slender_kphi_floor", {
        "member": {
            "code": "concrete", "b": 300.0, "h": 300.0, "d": 250.0, "fck": 20.0, "fyk": 500.0,
            "bars": [[-100.0, -100.0, 500.0], [100.0, -100.0, 500.0], [-100.0, 100.0, 500.0], [100.0, 100.0, 500.0]],
            "column": {"lengths": [7500.0, 7500.0], "creep": 2.0, "rm": 1.0, "dz": 250.0},
        },
        "actions": [{"n": 400000.0, "my": 10000000.0}],
    })
    # The far end governs in double curvature with the imperfection in the same plane.
    add("conc_col_double_curvature", {
        "member": {
            "code": "concrete", "b": 900.0, "h": 250.0, "d": 200.0, "fck": 30.0, "fyk": 500.0,
            "bars": [[-400.0, -75.0, 500.0], [400.0, -75.0, 500.0], [-400.0, 75.0, 500.0], [400.0, 75.0, 500.0]],
            "column": {"lengths": [5500.0, 2500.0], "creep": 1.5, "rm": -1.0, "dz": 850.0},
        },
        "actions": [{"n": 1500000.0, "my": 120000000.0}],
    })

    # 7. Span-to-depth: rho < rho0, rho == rho0, rho > rho0
    for tag, req, comp, ksys in [
        ("low_rho", 500.0, 0.0, 1.0),
        ("eq_rho0", 135000.0 * 1e-3 * math.sqrt(30.0), 0.0, 1.3),
        ("high_rho", 1400.0, 400.0, 1.5),
    ]:
        mem_sp = {
            "code": "concrete",
            "b": 300.0,
            "h": 500.0,
            "d": 450.0,
            "fck": 30.0,
            "fyk": 500.0,
            "bars": [[-100.0, -200.0, 700.0], [100.0, -200.0, 700.0], [-100.0, 200.0, 200.0], [100.0, 200.0, 200.0]],
            "span": {"length": 7200.0, "k": ksys, "required": req, "compression": comp, "stress": 280.0},
        }
        add(f"conc_span_{tag}", {"member": mem_sp, "actions": [{"my": 120000000.0}]})

    # 8. Annex overrides (inline & file)
    mem_an = {
        "code": "concrete",
        "b": 300.0,
        "h": 500.0,
        "d": 450.0,
        "fck": 30.0,
        "fyk": 500.0,
        "bars": [[-100.0, -200.0, 500.0], [100.0, -200.0, 500.0]],
    }
    annex_c = {"gamma_c": 1.6, "gamma_s": 1.2, "alpha_cc": 0.85, "crdc": 0.15}
    add("conc_annex_inline", {"annex": annex_c, "member": mem_an, "actions": [{"my": 120000000.0, "vz": 65000.0}]})
    add("conc_annex_file", {"member": mem_an, "actions": [{"my": 120000000.0, "vz": 65000.0}]}, annex_file=annex_c)

    return cases


def build_timber_cases() -> List[Dict[str, Any]]:
    cases: List[Dict[str, Any]] = []

    def add(cid: str, payload: Dict[str, Any], annex_file: Optional[Dict[str, Any]] = None) -> None:
        cases.append({"id": cid, "code": "timber", "payload": payload, "annex_file": annex_file})

    # 1. All 6 grades x all 3 service classes x all 5 durations (sampled systematically to cover every pair)
    grades = ["C16", "C24", "C30", "GL24h", "GL28h", "GL32h"]
    durations = ["Permanent", "Long", "Medium", "Short", "Instant"]
    for g in grades:
        for sc in (1, 2, 3):
            dur = durations[(grades.index(g) + sc) % len(durations)]
            mem = {
                "code": "timber",
                "b": 120.0,
                "h": 280.0,
                "ly": 3600.0,
                "lz": 2400.0,
                "effective_lt": 2400.0,
                "grade": g,
                "service": sc,
                "duration": dur,
                "deflection": {"permanent": 5.0, "variable": 6.0, "psi2": 0.3, "limit": 18.0},
            }
            add(f"timb_{g}_sc{sc}_{dur}", {"member": mem, "actions": [
                {"n": 60000.0, "my": 10000000.0, "mz": 2000000.0, "vy": 3000.0, "vz": 12000.0},
                {"n": -40000.0, "my": 8000000.0, "mz": 1500000.0},
            ]})

    # Cover all 3 x 5 service/duration combinations explicitly
    for sc in (1, 2, 3):
        for dur in durations:
            mem = {
                "code": "timber",
                "b": 100.0,
                "h": 200.0,
                "ly": 2500.0,
                "lz": 2500.0,
                "effective_lt": 2500.0,
                "grade": "C24",
                "service": sc,
                "duration": dur,
            }
            add(f"timb_kmod_sc{sc}_{dur}", {"member": mem, "actions": [{"my": 5000000.0}]})

    # 2. Buckling stocky (lam_rel <= 0.3) to slender (lam_rel > 0.3) & LTB across all 3 regimes
    for tag, b, h, ly, lz, lef, grade in [
        ("stocky_solid", 200.0, 200.0, 500.0, 500.0, 500.0, "C24"),
        ("slender_solid", 100.0, 200.0, 4500.0, 3500.0, 3500.0, "C24"),
        ("stocky_glulam", 200.0, 200.0, 500.0, 500.0, 500.0, "GL28h"),
        ("slender_glulam", 120.0, 360.0, 6000.0, 4000.0, 4000.0, "GL28h"),
        ("ltb_low", 140.0, 280.0, 2000.0, 1200.0, 1200.0, "C24"),
        ("ltb_mid", 100.0, 400.0, 5000.0, 4500.0, 4500.0, "C24"),
        ("ltb_high", 80.0, 480.0, 8000.0, 8000.0, 8000.0, "GL32h"),
    ]:
        mem = {
            "code": "timber",
            "b": b,
            "h": h,
            "ly": ly,
            "lz": lz,
            "effective_lt": lef,
            "grade": grade,
            "service": 1,
            "duration": "Medium",
        }
        add(f"timb_stab_{tag}", {"member": mem, "actions": [
            {"n": 50000.0},
            {"my": 15000000.0},
            {"n": 40000.0, "my": 12000000.0, "mz": 1500000.0},
        ]})

    # 3. Annex overrides (inline & file)
    mem_t = {
        "code": "timber",
        "b": 100.0,
        "h": 300.0,
        "ly": 3000.0,
        "lz": 1500.0,
        "effective_lt": 1500.0,
        "grade": "C24",
        "service": 2,
        "duration": "Short",
    }
    annex_t = {"solid": 1.25, "glulam": 1.2, "kcr": 0.8}
    add("timb_annex_inline", {"annex": annex_t, "member": mem_t, "actions": [{"my": 12000000.0, "vz": 15000.0}]})
    add("timb_annex_file", {"member": mem_t, "actions": [{"my": 12000000.0, "vz": 15000.0}]}, annex_file=annex_t)

    return cases


def build_error_cases() -> List[Dict[str, Any]]:
    """Invalid inputs that the CLI should reject with non-zero exit code."""
    missing = next(c["payload"] for c in build_steel_cases() if c["id"] == "steel_height_C1")
    del missing["member"]["lateral"]["General"]["critical"]["Computed"]["load"]
    return [
        {"id": "err_steel_missing_load", "payload": missing},
        {
            "id": "err_empty_actions",
            "payload": {
                "member": {"code": "timber", "b": 100, "h": 200, "ly": 2000, "lz": 2000, "effective_lt": 2000, "grade": "C24", "service": 1, "duration": "Medium"},
                "actions": [],
            },
        },
        {
            "id": "err_steel_open_torsion",
            "payload": {
                "member": {
                    "code": "steel", "shape": {"I": {"flange": 8, "web": 30}},
                    "area": 4000, "iy": 4e7, "iz": 4e6, "wy": 4e5, "wz": 8e4,
                    "avy": 2000, "avz": 1500, "fy": 235, "lengths": [3000, 3000],
                    "alpha": [0.21, 0.34], "lateral": "Restrained",
                    "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}},
                },
                "actions": [{"t": 1000000}],
            },
        },
        {
            "id": "err_steel_inconsistent_chs",
            "payload": {
                "member": {
                    "code": "steel", "shape": {"Chs": {"dt": 100}},
                    "area": 2000, "iy": 1e7, "iz": 1e7, "wy": 1e5, "wz": 1e5,
                    "avy": 1200, "avz": 1200, "fy": 235, "lengths": [3000, 3000],
                    "alpha": [0.21, 0.21], "lateral": "Restrained",
                    "method": {"A": {"cmy": 1, "cmz": 1, "cmlt": 1}},
                },
                "actions": [{"n": 100000}],
            },
        },
        {
            "id": "err_conc_fck_over_50",
            "payload": {
                "member": {
                    "code": "concrete", "b": 300, "h": 500, "d": 450, "fck": 55, "fyk": 500,
                    "bars": [[-100, -200, 500], [100, -200, 500]],
                },
                "actions": [{"my": 50000000}],
            },
        },
        {
            "id": "err_conc_cot_over_max",
            "payload": {
                "member": {
                    "code": "concrete", "b": 300, "h": 500, "d": 450, "fck": 30, "fyk": 500,
                    "bars": [[-100, -200, 500], [100, -200, 500]],
                    "links": {"area_per_mm": 0.5, "cot": 3.0},
                },
                "actions": [{"vz": 100000}],
            },
        },
        {
            "id": "err_timber_b_gt_h",
            "payload": {
                "member": {"code": "timber", "b": 300, "h": 200, "ly": 2000, "lz": 2000, "effective_lt": 2000, "grade": "C24", "service": 1, "duration": "Medium"},
                "actions": [{"my": 1000000}],
            },
        },
        {
            "id": "err_steel_plastic_high_shear",
            "payload": {
                "member": {
                    "code": "steel", "shape": {"I": {"flange": 8, "web": 30}},
                    "area": 4000, "iy": 4e7, "iz": 4e6, "wy": 4e5, "wz": 8e4,
                    "avy": 2000, "avz": 1500, "fy": 235, "lengths": [3000, 3000],
                    "alpha": [0.21, 0.34], "plastic": {"wy": 460000, "wz": 110000, "a": 0.4},
                    "lateral": "Restrained", "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}},
                },
                "actions": [{"my": 20000000, "vz": 150000}],
            },
        },
        {
            "id": "err_steel_plastic_class3",
            "payload": {
                "member": {
                    "code": "steel", "shape": {"I": {"flange": 12, "web": 40}},
                    "area": 4000, "iy": 4e7, "iz": 4e6, "wy": 4e5, "wz": 8e4,
                    "avy": 2000, "avz": 1500, "fy": 235, "lengths": [3000, 3000],
                    "alpha": [0.21, 0.34], "plastic": {"wy": 460000, "wz": 110000, "a": 0.4},
                    "lateral": "Restrained", "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}},
                },
                "actions": [{"my": 20000000}],
            },
        },
        {
            "id": "err_steel_transverse_nonfork",
            "payload": {
                "member": {
                    "code": "steel", "shape": {"I": {"flange": 8, "web": 30}},
                    "area": 4000, "iy": 4e7, "iz": 4e6, "wy": 4e5, "wz": 8e4,
                    "avy": 2000, "avz": 1500, "fy": 235, "lengths": [3000, 3000],
                    "alpha": [0.21, 0.34],
                    "lateral": {"General": {"alpha": 0.34, "critical": {"Computed": {"length": 5000, "k": 0.7, "kw": 0.5, "it": 2e5, "iw": 1e11, "load": {"Midpoint": 0}}}}},
                    "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}},
                },
                "actions": [{"my": 20000000}],
            },
        },
    ]


def check_floor(payload, station, name, rows, reference):
    """Compare M02 and the total with the reference first-order moments."""
    action = payload["actions"][station]
    values = rows[station, name]["values"]
    applied = [rows[station, "curvature " + axis]["values"]["ei"] for axis in "yz"]
    assert sum(e > 0 for e in applied) == 1
    first = reference["total"] - reference["second"]
    if values["ei"]:
        assert math.isclose(values["ei"], reference["ei"])
        equivalent, far = reference["equivalent"], reference["far"]
    else:
        # The orthogonal first-order moment is an input, independent of the reference floor.
        first = abs(action.get("m" + name[-1], 0.))
        rm = payload["member"]["column"]["rm"]
        equivalent, far = max(0.6 + 0.4 * rm, 0.4) * first, abs(rm) * first
    assert math.isclose(values["m02"], first)
    assert math.isclose(values["total"], max(equivalent + reference["second"], first, far + reference["second"] / 2))


def compare_case(
    case: Dict[str, Any],
    binary: Path,
    tol_abs: float = 1e-4,
    tol_rel: float = 1e-4,
) -> Dict[str, Any]:
    cid = case["id"]
    code = case["code"]
    payload = case["payload"]
    annex_file = case.get("annex_file")

    rc, cli_out, stderr = run_cli(payload, annex_file_data=annex_file, binary=binary)
    if rc != 0 or cli_out is None:
        return {
            "id": cid,
            "code": code,
            "status": "cli_error",
            "rc": rc,
            "stderr": stderr,
            "comparisons": [],
            "disagreements": [{"case": cid, "kind": "cli_error", "stderr": stderr}],
        }

    ref_fn = REF_DISPATCH[code]
    ref_out = ref_fn(payload, annex_override=annex_file)

    cli_map: Dict[Tuple[int, str], Dict[str, Any]] = {}
    for chk in cli_out["checks"]:
        key = (int(chk["station"]), chk["name"])
        cli_map[key] = chk

    ref_map: Dict[Tuple[int, str], Dict[str, Any]] = {}
    for chk in ref_out["checks"]:
        key = (int(chk["station"]), chk["name"])
        ref_map[key] = chk

    comparisons = []
    disagreements = []

    all_keys = sorted(set(cli_map.keys()) | set(ref_map.keys()))
    for key in all_keys:
        st, name = key
        c_chk = cli_map.get(key)
        r_chk = ref_map.get(key)
        if c_chk is None or r_chk is None:
            disagreements.append({
                "case": cid,
                "code": code,
                "station": st,
                "name": name,
                "clause": (c_chk or r_chk)["clause"],
                "kind": "missing_check",
                "in_cli": c_chk is not None,
                "in_ref": r_chk is not None,
                "cli_val": c_chk["utilisation"] if c_chk else None,
                "ref_val": r_chk["utilisation"] if r_chk else None,
            })
            continue

        clause = c_chk["clause"]
        u_cli = float(c_chk["utilisation"])
        u_ref = float(r_chk["utilisation"])
        diff_abs = abs(u_cli - u_ref)
        denom = max(abs(u_cli), abs(u_ref), 1.0)
        diff_rel = diff_abs / denom

        val_diffs = {}
        for vk, rv in r_chk.get("values", {}).items():
            if vk in c_chk.get("values", {}):
                cv = float(c_chk["values"][vk])
                rv_f = float(rv)
                vd = abs(cv - rv_f) / max(abs(cv), abs(rv_f), 1.0)
                val_diffs[vk] = (cv, rv_f, vd)

        if cid.startswith("conc_col_") and name.startswith("curvature "):
            check_floor(payload, st, name, cli_map, r_chk["values"])
        for field in ("ei", "total", "second", "lambda_y", "lambda_z", "mcr"):
            if cid.startswith("conc_col_") and field in ("ei", "total"):
                continue  # checked against the selected plane in check_floor
            if field in r_chk.get("values", {}) and (field not in val_diffs or val_diffs[field][2] > tol_rel):
                if cid.startswith(("steel_height_", "steel_shell_", "conc_col_")):
                    raise AssertionError((cid, st, name, field, val_diffs.get(field)))

        comp_rec = {
            "case": cid,
            "code": code,
            "station": st,
            "name": name,
            "clause": clause,
            "u_cli": u_cli,
            "u_ref": u_ref,
            "diff_abs": diff_abs,
            "diff_rel": diff_rel,
        }
        comparisons.append(comp_rec)

        if diff_abs > tol_abs and diff_rel > tol_rel:
            disagreements.append({
                "case": cid,
                "code": code,
                "station": st,
                "name": name,
                "clause": clause,
                "kind": "utilisation_mismatch",
                "u_cli": u_cli,
                "u_ref": u_ref,
                "diff_abs": diff_abs,
                "diff_rel": diff_rel,
                "cli_values": c_chk.get("values", {}),
                "ref_values": r_chk.get("values", {}),
            })

    return {
        "id": cid,
        "code": code,
        "status": "ok",
        "comparisons": comparisons,
        "disagreements": disagreements,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Independent validation for aich-codecheck")
    parser.add_argument("--json-out", type=str, default=None, help="Optional path to save full results JSON")
    parser.add_argument("--tol", type=float, default=1e-4, help="Absolute/relative tolerance for disagreement")
    args = parser.parse_args()

    binary = find_binary()
    all_cases: List[Dict[str, Any]] = []
    all_cases.extend(build_steel_cases())
    all_cases.extend(build_concrete_cases())
    all_cases.extend(build_timber_cases())
    for we in get_worked_examples():
        all_cases.append({"id": we["id"], "code": we["code"], "payload": we["payload"], "worked_example": True})

    clause_stats: Dict[str, Dict[str, Any]] = defaultdict(lambda: {"count": 0, "max_abs": 0.0, "max_rel": 0.0, "disagreements": 0})
    all_disagreements: List[Dict[str, Any]] = []
    cli_errors: List[Dict[str, Any]] = []
    total_comparisons = 0

    for case in all_cases:
        res = compare_case(case, binary, tol_abs=args.tol, tol_rel=args.tol)
        if res["status"] != "ok":
            cli_errors.append(res)
            continue
        for c in res["comparisons"]:
            total_comparisons += 1
            st = clause_stats[c["clause"]]
            st["count"] += 1
            if c["diff_abs"] > st["max_abs"]:
                st["max_abs"] = c["diff_abs"]
            if c["diff_rel"] > st["max_rel"]:
                st["max_rel"] = c["diff_rel"]
        for d in res["disagreements"]:
            all_disagreements.append(d)
            if "clause" in d:
                clause_stats[d["clause"]]["disagreements"] += 1

    compare_columns(all_cases)

    # Run error cases
    error_results = []
    for ec in build_error_cases():
        rc, _, stderr = run_cli(ec["payload"], binary=binary)
        error_results.append({"id": ec["id"], "rc": rc, "rejected": rc != 0, "stderr": stderr})

    print(f"Total cases: {len(all_cases)} (including {len(get_worked_examples())} worked examples)")
    print(f"Total check comparisons: {total_comparisons}")
    print(f"CLI unexpected errors: {len(cli_errors)}")
    print(f"Total disagreements (tol={args.tol}): {len(all_disagreements)}")
    print("\nPer-clause summary:")
    for clause in sorted(clause_stats.keys()):
        st = clause_stats[clause]
        print(f"  {clause:28s}  n={st['count']:4d}  max_abs={st['max_abs']:.3e}  max_rel={st['max_rel']:.3e}  disagree={st['disagreements']}")

    if cli_errors:
        print("\nCLI unexpected errors:")
        for e in cli_errors[:20]:
            print(f"  {e['id']}: rc={e['rc']} stderr={e['stderr']}")

    if all_disagreements:
        print("\nSample disagreements (up to 40):")
        for d in all_disagreements[:40]:
            print(f"  {d['case']} st={d.get('station')} {d.get('name')} ({d.get('clause')}): kind={d['kind']} cli={d.get('u_cli')} ref={d.get('u_ref')}")

    print("\nError-rejection cases:")
    for er in error_results:
        print(f"  {er['id']:26s}  rejected={er['rejected']}  rc={er['rc']}  stderr={er['stderr']}")

    if args.json_out:
        out_data = {
            "total_cases": len(all_cases),
            "total_comparisons": total_comparisons,
            "clause_stats": dict(clause_stats),
            "cli_errors": cli_errors,
            "disagreements": all_disagreements,
            "error_results": error_results,
        }
        with open(args.json_out, "w", encoding="utf-8") as fh:
            json.dump(out_data, fh, indent=2)

    differences_changed = changed(all_disagreements)
    protected = ("steel_height_", "steel_shell_")
    return int(bool(cli_errors) or any(not e["rejected"] for e in error_results)
               or differences_changed or any(d["case"].startswith(protected) for d in all_disagreements))


if __name__ == "__main__":
    raise SystemExit(main())
