"""18 published worked examples across EN 1993-1-1, EN 1992-1-1, and EN 1995-1-1.

Citations use technical report identifiers, standard designations, and publication
years only (no personal, company, product, machine, or host names).
"""

from typing import Any, Dict, List


def get_worked_examples() -> List[Dict[str, Any]]:
    """Return list of 18 worked example definitions for independent validation."""
    return [
        # =====================================================================
        # STEEL — EN 1993-1-1 & EN 1993-1-5 (6 examples)
        # =====================================================================
        {
            "id": "WE-S1",
            "code": "steel",
            "title": "IPE 300 S355 laterally unrestrained beam under UDL (LTB General)",
            "citation": "EU RFCS NCCI Document SX001a-EN-EU (2006); EN 1993-1-1 §§5.5, 6.2.5, 6.2.6, 6.3.2.2",
            "payload": {
                "member": {
                    "code": "steel",
                    "shape": {"I": {"flange": 5.36, "web": 35.01}},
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
                    "plastic": {"wy": 628400.0, "wz": 125200.0, "a": 0.398},
                    "lateral": {
                        "General": {
                            "alpha": 0.34,
                            "critical": {
                                "Computed": {
                                    "length": 5000.0,
                                    "k": 1.0,
                                    "kw": 1.0,
                                    "it": 201200.0,
                                    "iw": 1.259e11,
                                    "load": {"Distributed": 0.0},
                                }
                            },
                        }
                    },
                    "method": {"B": {"cmy": 0.9, "cmz": 0.9, "cmlt": 0.9}},
                },
                "actions": [{"my": 120000000.0, "vz": 96000.0}],
            },
        },
        {
            "id": "WE-S2",
            "code": "steel",
            "title": "HEB 300 S355 pinned column under pure compression (L = 4.5 m)",
            "citation": "EU RFCS NCCI Document SX002a-EN-EU (2006); EN 1993-1-1 §§5.5, 6.2.4, 6.3.1",
            "payload": {
                "member": {
                    "code": "steel",
                    "shape": {"I": {"flange": 6.74, "web": 18.55}},
                    "area": 14910.0,
                    "iy": 251700000.0,
                    "iz": 85630000.0,
                    "wy": 1678000.0,
                    "wz": 570900.0,
                    "avy": 11400.0,
                    "avz": 4743.0,
                    "fy": 355.0,
                    "lengths": [4500.0, 4500.0],
                    "alpha": [0.34, 0.49],
                    "lateral": "Restrained",
                    "method": {"B": {"cmy": 1.0, "cmz": 1.0, "cmlt": 1.0}},
                },
                "actions": [{"n": 3200000.0}],
            },
        },
        {
            "id": "WE-S3",
            "code": "steel",
            "title": "HEB 240 S235 beam-column, compression + major bending (Annex B, Rolled LTB)",
            "citation": "ECCS TC8 Publication No. 119 (2006); EN 1993-1-1 §§6.3.1, 6.3.2.3, 6.3.3 Annex B",
            "payload": {
                "member": {
                    "code": "steel",
                    "shape": {"I": {"flange": 5.53, "web": 16.4}},
                    "area": 10600.0,
                    "iy": 112600000.0,
                    "iz": 39230000.0,
                    "wy": 938300.0,
                    "wz": 326900.0,
                    "avy": 8160.0,
                    "avz": 3323.0,
                    "fy": 235.0,
                    "lengths": [5000.0, 5000.0],
                    "alpha": [0.34, 0.49],
                    "lateral": {
                        "Rolled": {
                            "alpha": 0.34,
                            "critical": {
                                "Computed": {
                                    "length": 5000.0,
                                    "k": 1.0,
                                    "kw": 1.0,
                                    "it": 1027000.0,
                                    "iw": 4.869e11,
                                    "load": "UniformMoment",
                                }
                            },
                        }
                    },
                    "method": {"B": {"cmy": 0.9, "cmz": 0.9, "cmlt": 0.9}},
                },
                "actions": [{"n": 1000000.0, "my": 85000000.0}],
            },
        },
        {
            "id": "WE-S4",
            "code": "steel",
            "title": "HEB 240 S235 beam-column, compression + biaxial bending (Annex A)",
            "citation": "ECCS TC8 Publication No. 119 (2006); EN 1993-1-1 §6.3.3 Annex A",
            "payload": {
                "member": {
                    "code": "steel",
                    "shape": {"I": {"flange": 5.53, "web": 16.4}},
                    "area": 10600.0,
                    "iy": 112600000.0,
                    "iz": 39230000.0,
                    "wy": 938300.0,
                    "wz": 326900.0,
                    "avy": 8160.0,
                    "avz": 3323.0,
                    "fy": 235.0,
                    "lengths": [5000.0, 5000.0],
                    "alpha": [0.34, 0.49],
                    "lateral": "Restrained",
                    "method": {"A": {"cmy": 0.9, "cmz": 0.85, "cmlt": 1.0}},
                },
                "actions": [{"n": 900000.0, "my": 65000000.0, "mz": 22000000.0}],
            },
        },
        {
            "id": "WE-S5",
            "code": "steel",
            "title": "SHS 200x200x10 S355 hot-finished hollow column, biaxial bending + compression",
            "citation": "Structural Hollow Sections Worked Examples P374 (2008); EN 1993-1-1 §§6.2.9.1, 6.3.1, 6.3.3",
            "payload": {
                "member": {
                    "code": "steel",
                    "shape": {"Rhs": {"flange": 17.0, "web": 17.0}},
                    "area": 7490.0,
                    "iy": 44700000.0,
                    "iz": 44700000.0,
                    "wy": 447000.0,
                    "wz": 447000.0,
                    "avy": 3745.0,
                    "avz": 3745.0,
                    "fy": 355.0,
                    "lengths": [4000.0, 4000.0],
                    "alpha": [0.21, 0.21],
                    "plastic": {"wy": 527000.0, "wz": 527000.0, "a": 0.466, "af": 0.466},
                    "wt": 647000.0,
                    "lateral": "Restrained",
                    "method": {"B": {"cmy": 0.9, "cmz": 0.9, "cmlt": 1.0}},
                },
                "actions": [{"n": 800000.0, "my": 55000000.0, "mz": 30000000.0}],
            },
        },
        {
            "id": "WE-S6",
            "code": "steel",
            "title": "Class 4 welded I-girder (slender web & flange) under compression + bending",
            "citation": "JRC Scientific and Technical Report EUR 25178 EN (2012); EN 1993-1-5 §§4.2-4.4",
            "payload": {
                "member": {
                    "code": "steel",
                    # Sharp-cornered welded I: tf=10, tw=6, cf=160 (flange=16), cw=480 (web=80)
                    # b = 2*160 + 6 = 326, h = 480 + 20 = 500
                    # A = 2*326*10 + 480*6 = 6520 + 2880 = 9400
                    # Iy = 326*500^3/12 - 320*480^3/12 = 3395833333.33 - 2949120000 = 446713333.33
                    # Iz = 2*10*326^3/12 + 480*6^3/12 = 57743760 + 8640 = 57752400
                    "shape": {"I": {"flange": 16.0, "web": 80.0}},
                    "plates": {"tf": 10.0, "tw": 6.0},
                    "area": 9400.0,
                    "iy": 446713333.3333333,
                    "iz": 57752400.0,
                    "wy": 1786853.3333333333,
                    "wz": 354309.2024539877,
                    "avy": 6520.0,
                    "avz": 2880.0,
                    "fy": 355.0,
                    "lengths": [6000.0, 3000.0],
                    "alpha": [0.34, 0.49],
                    "lateral": "Restrained",
                    "method": {"B": {"cmy": 1.0, "cmz": 1.0, "cmlt": 1.0}},
                },
                "actions": [{"n": 600000.0, "my": 220000000.0}],
            },
        },
        # =====================================================================
        # CONCRETE — EN 1992-1-1 (6 examples)
        # =====================================================================
        {
            "id": "WE-C1",
            "code": "concrete",
            "title": "Singly-reinforced C30/37 rectangular beam, bending + shear without links",
            "citation": "JRC Technical Report EUR 26566 EN (2014); EN 1992-1-1 §§6.1, 6.2.2, 9.2.1.1",
            "payload": {
                "member": {
                    "code": "concrete",
                    "b": 300.0,
                    "h": 500.0,
                    "d": 450.0,
                    "fck": 30.0,
                    "fyk": 500.0,
                    "bars": [[-90.0, -200.0, 490.87], [0.0, -200.0, 490.87], [90.0, -200.0, 490.87]],
                },
                "actions": [{"my": 180000000.0, "vz": 75000.0}],
            },
        },
        {
            "id": "WE-C2",
            "code": "concrete",
            "title": "Doubly-reinforced C30/37 beam with vertical shear links (cot=2.5, alpha_cc=0.85)",
            "citation": "EC2 Worked Examples Report (2008); EN 1992-1-1 §§6.1, 6.2.3, 9.2.2",
            "payload": {
                "annex": {"alpha_cc": 0.85},
                "member": {
                    "code": "concrete",
                    "b": 300.0,
                    "h": 500.0,
                    "d": 450.0,
                    "fck": 30.0,
                    "fyk": 500.0,
                    "bars": [
                        [-90.0, -200.0, 490.87],
                        [0.0, -200.0, 490.87],
                        [90.0, -200.0, 490.87],
                        [-90.0, 200.0, 201.06],
                        [90.0, 200.0, 201.06],
                    ],
                    "links": {"area_per_mm": 0.3353, "cot": 2.5},
                },
                "actions": [{"my": 195000000.0, "vz": 110000.0}],
            },
        },
        {
            "id": "WE-C3",
            "code": "concrete",
            "title": "Stocky C25/30 300x300 mm column under compression + uniaxial moment",
            "citation": "EC2 Worked Examples Report (2008); EN 1992-1-1 §§5.8.3.1, 6.1, 9.5.2",
            "payload": {
                "member": {
                    "code": "concrete",
                    "b": 300.0,
                    "h": 300.0,
                    "d": 255.0,
                    "fck": 25.0,
                    "fyk": 500.0,
                    "bars": [
                        [-105.0, -105.0, 314.16],
                        [105.0, -105.0, 314.16],
                        [-105.0, 105.0, 314.16],
                        [105.0, 105.0, 314.16],
                    ],
                    "column": {"lengths": [2600.0, 2600.0], "creep": 1.2, "rm": 0.5, "dz": 255.0},
                },
                "actions": [{"n": 900000.0, "my": 35000000.0}],
            },
        },
        {
            "id": "WE-C4",
            "code": "concrete",
            "title": "Slender C30/37 300x400 mm column, nominal curvature second-order moment",
            "citation": "JRC Technical Report EUR 26566 EN (2014); EN 1992-1-1 §§5.8.3.1, 5.8.8, 6.1",
            "payload": {
                "member": {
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
                    "column": {"lengths": [6000.0, 4500.0], "creep": 1.8, "rm": 1.0, "dz": 250.0},
                },
                "actions": [{"n": 1100000.0, "my": 55000000.0}],
            },
        },
        {
            "id": "WE-C5",
            "code": "concrete",
            "title": "Slender C40/50 350x350 mm column under compression + biaxial bending",
            "citation": "EC2 Worked Examples Report (2008); EN 1992-1-1 §§5.8.8, 6.1, 9.5.2",
            "payload": {
                "member": {
                    "code": "concrete",
                    "b": 350.0,
                    "h": 350.0,
                    "d": 300.0,
                    "fck": 40.0,
                    "fyk": 500.0,
                    "bars": [
                        [-125.0, -125.0, 490.87],
                        [125.0, -125.0, 490.87],
                        [-125.0, 125.0, 490.87],
                        [125.0, 125.0, 490.87],
                    ],
                    "column": {"lengths": [5500.0, 5500.0], "creep": 1.5, "rm": 0.8, "dz": 300.0},
                },
                "actions": [{"n": 1200000.0, "my": 45000000.0, "mz": 30000000.0}],
            },
        },
        {
            "id": "WE-C6",
            "code": "concrete",
            "title": "C30/37 simply supported beam span-to-depth deflection check (rho > rho0)",
            "citation": "JRC Technical Report EUR 26566 EN (2014); EN 1992-1-1 §7.4.2 Eqs. (7.16b), (7.17)",
            "payload": {
                "member": {
                    "code": "concrete",
                    "b": 300.0,
                    "h": 550.0,
                    "d": 500.0,
                    "fck": 30.0,
                    "fyk": 500.0,
                    "bars": [
                        [-100.0, -225.0, 628.32],
                        [100.0, -225.0, 628.32],
                        [-100.0, 225.0, 226.19],
                        [100.0, 225.0, 226.19],
                    ],
                    "span": {
                        "length": 7500.0,
                        "k": 1.0,
                        "required": 1200.0,
                        "compression": 400.0,
                        "stress": 295.0,
                    },
                },
                "actions": [{"my": 210000000.0}],
            },
        },
        # =====================================================================
        # TIMBER — EN 1995-1-1 (6 examples)
        # =====================================================================
        {
            "id": "WE-T1",
            "code": "timber",
            "title": "C24 solid softwood floor beam (100x240 mm, SC1, Medium) + SLS deflection",
            "citation": "Timber Engineering Educational Material TEM (2008); EN 1995-1-1 §§2.2.3, 6.1.6, 6.1.7, 6.3.3",
            "payload": {
                "member": {
                    "code": "timber",
                    "b": 100.0,
                    "h": 240.0,
                    "ly": 4200.0,
                    "lz": 1400.0,
                    "effective_lt": 1400.0,
                    "grade": "C24",
                    "service": 1,
                    "duration": "Medium",
                    "deflection": {"permanent": 4.2, "variable": 5.8, "psi2": 0.3, "limit": 16.8},
                },
                "actions": [{"my": 11500000.0, "vz": 11000.0}],
            },
        },
        {
            "id": "WE-T2",
            "code": "timber",
            "title": "GL24h glulam unrestrained roof beam (140x480 mm, SC1, Short) — LTB governing",
            "citation": "Timber Engineering Educational Material TEM (2008); EN 1995-1-1 §6.3.3",
            "payload": {
                "member": {
                    "code": "timber",
                    "b": 140.0,
                    "h": 480.0,
                    "ly": 6000.0,
                    "lz": 6000.0,
                    "effective_lt": 6000.0,
                    "grade": "GL24h",
                    "service": 1,
                    "duration": "Short",
                },
                "actions": [{"my": 65000000.0, "vz": 43000.0}],
            },
        },
        {
            "id": "WE-T3",
            "code": "timber",
            "title": "C24 solid timber pinned column (140x140 mm, L=3.2 m, SC2, Medium)",
            "citation": "Eurocode 5 Design Handbook (2008); EN 1995-1-1 §§6.1.4, 6.3.2",
            "payload": {
                "member": {
                    "code": "timber",
                    "b": 140.0,
                    "h": 140.0,
                    "ly": 3200.0,
                    "lz": 3200.0,
                    "effective_lt": 3200.0,
                    "grade": "C24",
                    "service": 2,
                    "duration": "Medium",
                },
                "actions": [{"n": 110000.0}],
            },
        },
        {
            "id": "WE-T4",
            "code": "timber",
            "title": "GL28h glulam beam-column (160x320 mm, SC2, Medium), compression + bending",
            "citation": "Eurocode 5 Design Handbook (2008); EN 1995-1-1 §§6.2.4, 6.3.2, 6.3.3",
            "payload": {
                "member": {
                    "code": "timber",
                    "b": 160.0,
                    "h": 320.0,
                    "ly": 4500.0,
                    "lz": 3000.0,
                    "effective_lt": 3000.0,
                    "grade": "GL28h",
                    "service": 2,
                    "duration": "Medium",
                },
                "actions": [{"n": 180000.0, "my": 22000000.0}],
            },
        },
        {
            "id": "WE-T5",
            "code": "timber",
            "title": "C16 solid timber truss tie (80x160 mm, SC3, Long), tension + biaxial bending",
            "citation": "Timber Engineering Educational Material TEM (2008); EN 1995-1-1 §§6.1.2, 6.1.6, 6.2.3",
            "payload": {
                "member": {
                    "code": "timber",
                    "b": 80.0,
                    "h": 160.0,
                    "ly": 2500.0,
                    "lz": 2500.0,
                    "effective_lt": 2500.0,
                    "grade": "C16",
                    "service": 3,
                    "duration": "Long",
                },
                "actions": [{"n": -20000.0, "my": 1200000.0, "mz": 400000.0}],
            },
        },
        {
            "id": "WE-T6",
            "code": "timber",
            "title": "GL32h glulam purlin (120x360 mm, SC1, Permanent), biaxial bending + shear",
            "citation": "Eurocode 5 Design Handbook (2008); EN 1995-1-1 §§2.2.3, 6.1.6, 6.1.7",
            "payload": {
                "member": {
                    "code": "timber",
                    "b": 120.0,
                    "h": 360.0,
                    "ly": 5000.0,
                    "lz": 2500.0,
                    "effective_lt": 2500.0,
                    "grade": "GL32h",
                    "service": 1,
                    "duration": "Permanent",
                    "deflection": {"permanent": 8.0, "variable": 4.0, "psi2": 0.2, "limit": 20.0},
                },
                "actions": [{"my": 25000000.0, "mz": 3500000.0, "vy": 4000.0, "vz": 18000.0}],
            },
        },
    ]
