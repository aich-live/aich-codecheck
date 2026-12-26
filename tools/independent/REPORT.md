# Independent validation report

## 1. Scope and reproduction

Run `cargo build --release --locked` followed by `python3 tools/independent/validate.py`.
The suite compares the release CLI with Python calculations. This update includes review of
both implementations. The original independent review is recorded below for historical context.

The 161 cases include 18 worked examples, two class 4 tubes, elevated C1 and Stations loads,
a physical column height and a column in double curvature. All 10 invalid inputs were rejected,
including missing load and inconsistent CHS geometry. There were no unexpected CLI errors.

## 2. Per-clause summary for 0.2.0

The table counts paired utilisations. Both absolute and relative errors must exceed 0.0001
to flag a pair. Relative error uses the larger magnitude with a floor of one.
The 111 differences include 81 flagged pairs and 30 unpaired library checks. Unpaired checks
count only in the last column. Maxima use paired values only.

| Clause | Pairs | Max absolute | Max relative | Differences |
|---|---:|---:|---:|---:|
| `EN1992-1-1 (5.13N,5.33)` | 22 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1992-1-1 (6.2a,b)` | 45 | 4.441e-16 | 4.052e-16 | 0 |
| `EN1992-1-1 (6.8,6.9)` | 13 | 2.260e-01 | 2.260e-01 | 3 |
| `EN1992-1-1 (7.16)` | 4 | 1.110e-16 | 1.110e-16 | 0 |
| `EN1992-1-1 (9.5N)` | 13 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1992-1-1 3.1.7 / 6.1` | 58 | 1.641e-01 | 1.277e-01 | 12 |
| `EN1992-1-1 6.1` | 58 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1992-1-1 9.2.1.1` | 46 | 5.551e-17 | 5.551e-17 | 0 |
| `EN1992-1-1 9.5.2` | 12 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1993-1-1 (6.1)` | 0 | 0.000e+00 | 0.000e+00 | 10 |
| `EN1993-1-1 (6.28)` | 0 | 0.000e+00 | 0.000e+00 | 10 |
| `EN1993-1-1 (6.61)` | 120 | 3.537e-02 | 3.537e-02 | 18 |
| `EN1993-1-1 (6.62)` | 120 | 4.161e-02 | 3.986e-02 | 18 |
| `EN1993-1-1 6.2.10` | 4 | 3.194e-01 | 2.947e-01 | 3 |
| `EN1993-1-1 6.2.3` | 12 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1993-1-1 6.2.4` | 125 | 5.551e-17 | 5.551e-17 | 0 |
| `EN1993-1-1 6.2.5` | 137 | 5.551e-17 | 5.551e-17 | 0 |
| `EN1993-1-1 6.2.6` | 137 | 2.220e-16 | 2.220e-16 | 0 |
| `EN1993-1-1 6.2.7` | 10 | 5.551e-17 | 5.551e-17 | 0 |
| `EN1993-1-1 6.2.8` | 6 | 5.551e-17 | 5.551e-17 | 0 |
| `EN1993-1-1 6.2.9` | 103 | 3.000e-01 | 3.000e-01 | 19 |
| `EN1993-1-1 6.2.9.1` | 24 | 7.586e-01 | 7.586e-01 | 1 |
| `EN1993-1-1 6.3.1` | 120 | 3.331e-16 | 3.331e-16 | 0 |
| `EN1993-1-1 6.3.2` | 48 | 4.161e-02 | 3.986e-02 | 17 |
| `EN1993-1-6 8.5, D.1.2` | 2 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1995-1-1 2.2.3 / 7.2` | 38 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1995-1-1 2.4.1` | 80 | 0.000e+00 | 0.000e+00 | 0 |
| `EN1995-1-1 6.1.2` | 19 | 5.551e-17 | 5.551e-17 | 0 |
| `EN1995-1-1 6.1.4` | 61 | 5.551e-17 | 5.551e-17 | 0 |
| `EN1995-1-1 6.1.6` | 80 | 1.110e-16 | 1.110e-16 | 0 |
| `EN1995-1-1 6.1.7` | 80 | 1.110e-16 | 1.110e-16 | 0 |
| `EN1995-1-1 6.2.3` | 19 | 1.110e-16 | 1.110e-16 | 0 |
| `EN1995-1-1 6.2.4` | 61 | 1.110e-16 | 1.110e-16 | 0 |
| `EN1995-1-1 6.3.2` | 74 | 4.441e-16 | 2.220e-16 | 0 |
| `EN1995-1-1 6.3.3` | 80 | 4.441e-16 | 3.331e-16 | 0 |
| **Total** | **1831** | | | **111** |

See the [adjudication](../../docs/adjudication.md) for remaining differences.
D10 is closed for first-order eccentricity. The CLI floors M02 on the imperfect
plane only, before adding curvature. All tested column planes satisfy the floor comparison. The original
Python reference still applies both imperfections, uses M02 + M2 and retains full
block stress. The library tests one imperfection at a time, uses the braced envelope
and reduces stress for inclined partial blocks. Twelve paired strain utilisations differ,
including eight stations in the conc_col series. These differences remain visible.

### Independent stress integration

At the original reference demands, integrate the parabola–rectangle stress over
parallel strips. Split at projected corners and strain transitions and use three-point
Gaussian quadrature. Deduct the local concrete stress at each bar. The four checks
run separately from the paired totals above.

| Case | Parabola–rectangle utilisation |
|---|---:|
| conc_col_slender_bi_q1 | 0.889462 |
| conc_col_slender_bi_q3 | 0.339388 |
| conc_col_high_n | 1.241069 |
| House, 500 kN | 1.355796 |

The original high-N rectangular reference gives 1.120562 with simultaneous minima.
For separate trials, `fibre.py` integrates a 60 × 60 grid at hand-calculated demands.
The fibre results agree with strip integration within 0.2%. Rust regression targets
use the audit's rectangular fibres with 0.01 absolute tolerance for grid boundaries.

| Load | Governing My, Mz (kNm) | Parabola–rectangle | CLI rectangular |
|---|---|---:|---:|
| House 400 kN | 12.436, 15.436 | 0.97153 | 1.024 |
| House 500 kN | 12.167, 17.167 | 1.16540 | 1.259 |
| House 800 kN | 6.250, 17.250 | 10.65071 | 11.563 |
| conc_col_high_n 2400 kN | 41.096, 81.983 | 1.06308 | 1.285 |

The house at 400 kN passes under the parabola–rectangle law and fails under the
library block. See [calculations and house cases](../../docs/investigation-high-n.md)
for the transition approximation and axial limit.

---

**Historical baseline only.** Sections 3–6 describe the original run before corrections.
Their findings, worked values and rejection list refer to that earlier implementation.

## 3. Detailed Disagreement Analysis

Every disagreement observed across all 1,729 comparisons reduces to **11 distinct technical findings** (`D1`–`D11`), ordered by severity.

### D1. Concrete Linked Shear `V_Rd,max` Omits `alpha_cw` — **Library is wrong (unconservative at high compression)**

- **Clause:** EN 1992-1-1 §6.2.3(3) Eq. (6.9) and Eqs. (6.11aN)–(6.11cN).
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "concrete", "b": 300, "h": 500, "d": 450, "fck": 30, "fyk": 500,
    "bars": [[-100, -200, 800], [100, -200, 800], [-100, 200, 800], [100, 200, 800]],
    "links": {"area_per_mm": 1.2, "cot": 2.5}
  },
  "actions": [{"n": 2100000, "vz": 300000, "my": 100000000}]
}
```
- **Values (`linked shear`):**
  - CLI: `utilisation = 0.678077` (`vmax = 442427.59 N`, `vs = 528260.87 N`)
  - Reference: `utilisation = 0.904103` (`vmax = 331820.69 N`, `vs = 528260.87 N`)
- **Reading & verdict:** Eq. (6.9) multiplies the strut crushing capacity `V_Rd,max` by `alpha_cw`. Here `f_cd = 20 MPa`, `A_c = 150000 mm^2`, and `sigma_cp = N_Ed / A_c = 14 MPa = 0.70 f_cd`. Per Eq. (6.11cN), for `0.5 f_cd < sigma_cp <= f_cd`, `alpha_cw = 2.5 * (1 - sigma_cp / f_cd) = 0.75`. The library hardcodes `alpha_cw = 1.0`. While conservative for `0 < sigma_cp <= 0.5 f_cd`, omitting `alpha_cw` is **unconservative** for `sigma_cp > 0.6 f_cd` (understating utilisation by 25% in this example and by more as `sigma_cp -> f_cd`). **The library is wrong.**

---

### D2. Class 4 Steel Tension Resistance Uses `A_eff` Instead of Gross Area `A` — **Library is wrong (conservative)**

- **Clause:** EN 1993-1-1 §6.2.3(2) Eq. (6.6) vs §6.2.4(2) Eq. (6.11).
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "steel", "shape": {"I": {"flange": 16, "web": 55}}, "plates": {"tf": 10, "tw": 6},
    "area": 8500, "iy": 242694000, "iz": 57745740, "wy": 1386822.86, "wz": 354268.34,
    "avy": 6520, "avz": 1980, "fy": 235, "lengths": [4000, 4000], "alpha": [0.21, 0.34],
    "lateral": "Restrained", "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}}
  },
  "actions": [{"n": -799000}]
}
```
- **Values (`axial`, `EN1993-1-1 6.2.3`):**
  - CLI: `utilisation = 0.452163` (`nr = 1767062.25 N`)
  - Reference: `utilisation = 0.400000` (`nr = 1997500.00 N`)
- **Reading & verdict:** Under EN 1993-1-1 §6.2.3(2) Eq. (6.6), gross section tensile plastic resistance is `N_pl,Rd = A * f_y / gamma_M0` using the gross area `A`. Local plate buckling does not occur in tension; Class 4 effective area `A_eff` applies only to compression (§6.2.4 Eq. 6.11). The library uses `A_eff` for tension, underestimating `N_pl,Rd` by 11.5% here (also propagating to `combined`). **The library is wrong.**

---

### D3. Solid Timber Characteristic Strengths Use EN 338:2009 Rather Than EN 338:2016 — **Library is outdated (unconservative for C16 tension)**

- **Clause:** EN 1995-1-1 §2.4.1 / §6.1.2 / §6.1.4 / §6.3.2; EN 338:2016 Table 1 vs EN 338:2009 Table 1.
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "timber", "b": 100, "h": 200, "ly": 2000, "lz": 2000, "effective_lt": 2000,
    "grade": "C16", "service": 1, "duration": "Medium"
  },
  "actions": [{"n": -50000}]
}
```
- **Values (`parallel`, `EN1995-1-1 6.1.2 / 6.1.4`):**
  - CLI: `utilisation = 0.406250` (`nrd = 123076.92 N`, implying `f_t,0,k = 10.0 MPa`)
  - Reference: `utilisation = 0.477941` (`nrd = 104615.38 N`, using EN 338:2016 `f_t,0,k = 8.5 MPa`)
- **Reading & verdict:** Probing all supported solid grades shows the library embeds EN 338:2009 values (`C16: f_t,0,k = 10.0`; `C24: f_t,0,k = 14.0`; `C30: f_t,0,k = 18.0, f_c,0,k = 23.0 MPa`) rather than EN 338:2016 (`C16: 8.5`; `C24: 14.5`; `C30: 19.0 / 24.0 MPa`). For C16 tension, EN 338:2009 is **17.6% unconservative** relative to EN 338:2016, and the README does not state which EN 338 edition is used. For C30 compression buckling, `f_c,0,k = 23` vs `24` MPa also shifts `lambda_rel` by 2.15% (up to `4.08e-3` in utilisation). **The library should update to EN 338:2016 or explicitly document the 2009 edition.**

---

### D4. Glulam GL28h Tensile Strength Uses `22.4 MPa` Instead of `22.3 MPa` — **Library is slightly wrong (unconservative)**

- **Clause:** EN 1995-1-1 §6.1.2; EN 14080:2013 Table 4.
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "timber", "b": 100, "h": 200, "ly": 2000, "lz": 2000, "effective_lt": 2000,
    "grade": "GL28h", "service": 1, "duration": "Medium"
  },
  "actions": [{"n": -100000}]
}
```
- **Values (`parallel`):**
  - CLI: `utilisation = 0.348772` (`nrd = 286720.0 N`, implying `f_t,0,g,k = 22.4 MPa`)
  - Reference: `utilisation = 0.350336` (`nrd = 285440.0 N`, using EN 14080:2013 `f_t,0,g,k = 22.3 MPa`)
- **Reading & verdict:** EN 14080:2013 Table 4 specifies `f_t,0,g,k = 22.3 MPa` for GL28h (unlike `0.8 * 28 = 22.4 MPa`). All other glulam properties (`GL24h`, `GL28h`, `GL32h`) match EN 14080:2013 exactly. **The library is wrong by 0.45% (unconservative).**

---

### D5. Steel High-Shear Elastic Interaction Reports `u_normal + rho` Instead of `u_normal / (1 - rho)` — **Non-standard utilisation metric**

- **Clause:** EN 1993-1-1 §6.2.8(3) Eq. (6.29) and §6.2.10.
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "steel", "shape": {"I": {"flange": 8, "web": 30}},
    "area": 4000, "iy": 40000000, "iz": 4000000, "wy": 400000, "wz": 80000,
    "avy": 2000, "avz": 1500, "fy": 235, "lengths": [3000, 3000], "alpha": [0.21, 0.34],
    "lateral": "Restrained", "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}}
  },
  "actions": [{"my": 28200000, "vz": 132285.38}]
}
```
- **Values (`combined`, `EN1993-1-1 6.2.9 / 6.2.10`):**
  - CLI: `utilisation = 0.390000` (`rho = 0.090000`)
  - Reference: `utilisation = 0.329670` (`rho = 0.090000`)
- **Reading & verdict:** Here `u_my = 0.30` and `u_v = 0.65`, giving `rho = (2*0.65 - 1)^2 = 0.09`. Eq. (6.29) reduces yield strength to `(1 - rho) * f_y`, so demand divided by reduced capacity is `u_my / (1 - rho) = 0.30 / 0.91 = 0.32967`. The library instead computes `u_my + rho = 0.39` (and when torque `t > 0`, sums `u_ax + u_my + u_mz + u_v + u_t` as stated in the README). At the pass/fail threshold `u = 1.0` with `t = 0`, `u_normal / (1 - rho) <= 1` is algebraically equivalent to `u_normal + rho <= 1`, so pass/fail decisions agree; however, away from `1.0` the library's reported utilisation is not the demand-to-reduced-capacity ratio (it overstates utilisation when passing and understates exceedance when failing). **The library's formula is non-standard for reported utilisation, though pass/fail equivalent.**

---

### D6. Steel Elastic `bending` Row (§6.2.5) Sums Biaxial Ratios Instead of Taking Maximum — **Library reporting inconsistency**

- **Clause:** EN 1993-1-1 §6.2.5 Eq. (6.12) vs §6.2.9.2 Eq. (6.42).
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "steel", "shape": {"I": {"flange": 12, "web": 40}},
    "area": 4000, "iy": 40000000, "iz": 4000000, "wy": 400000, "wz": 80000,
    "avy": 2000, "avz": 1500, "fy": 235, "lengths": [3000, 3000], "alpha": [0.21, 0.34],
    "lateral": "Restrained", "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}}
  },
  "actions": [{"my": 23500000, "mz": 2820000}]
}
```
- **Values (`bending`, `EN1993-1-1 6.2.5`):**
  - CLI: `utilisation = 0.400000` (`myrd = 94.0e6`, `mzrd = 18.8e6`)
  - Reference: `utilisation = 0.250000` (`myrd = 94.0e6`, `mzrd = 18.8e6`)
- **Reading & verdict:** Here `|M_y|/M_y,Rd = 0.25` and `|M_z|/M_z,Rd = 0.15`. EN 1993-1-1 §6.2.5 Eq. (6.12) is a uniaxial bending check (`max = 0.25`), while biaxial interaction belongs under §6.2.9 (`combined`). For elastic sections, the library reports `u_my + u_mz = 0.40` in the §6.2.5 row, whereas for plastic Class 1/2 sections it reports `max(u_my, u_mz)` in the same row. This does not alter governing pass/fail (since `combined >= u_my + u_mz` for elastic sections), but **the library mislabels biaxial interaction under §6.2.5 for elastic sections**.

---

### D7. Steel Plastic CHS Combined Check Uses Additive `n + M_res/M_pl` vs `M_res / (M_pl*(1 - n))` — **Pass/fail equivalent metric difference**

- **Clause:** EN 1993-1-1 §6.2.9.1.
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "steel", "shape": {"Chs": {"dt": 30}},
    "area": 4049.16, "iy": 18944019, "iz": 18944019, "wy": 189440.19, "wz": 189440.19,
    "avy": 2577.78, "avz": 2577.78, "fy": 235, "plastic": {"wy": 249457.16, "wz": 249457.16},
    "lengths": [4000, 4000], "alpha": [0.21, 0.21], "lateral": "Restrained",
    "method": {"A": {"cmy": 0.9, "cmz": 0.9, "cmlt": 1.0}}
  },
  "actions": [{"n": 333043.4, "my": 11129611, "mz": 8903689}]
}
```
- **Values (`combined`):**
  - CLI: `utilisation = 0.593130` (`n_ratio + M_res / M_pl,Rd = 0.35 + 0.24313`)
  - Reference: `utilisation = 0.374046` (`M_res / (M_pl,Rd * (1 - n_ratio)) = 0.24313 / 0.65`)
- **Reading & verdict:** EN 1993-1-1 §6.2.9.1 does not tabulate a closed-form CHS formula; the README specifies a linear axial reduction with resultant bending. Both `n + M_res/M_pl <= 1` and `M_res / (M_pl*(1 - n)) <= 1` share the exact same pass/fail boundary `1.0`. The library's additive form avoids `0/0` at `n = 1` and matches standard linear interaction notation. **Neither side is wrong on pass/fail; the library's additive form is cleaner.**

---

### D8. Timber Biaxial Shear Uses Linear Sum `(|V_y| + |V_z|) / V_Rd` vs Vector Resultant — **Conservative library simplification**

- **Clause:** EN 1995-1-1 §6.1.7 Eq. (6.13).
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "timber", "b": 120, "h": 280, "ly": 3000, "lz": 2000, "effective_lt": 2000,
    "grade": "C24", "service": 1, "duration": "Medium"
  },
  "actions": [{"vy": 3000, "vz": 12000}]
}
```
- **Values (`shear`, `EN1995-1-1 6.1.7`):**
  - CLI: `utilisation = 0.406033` (`(|V_y| + |V_z|) / V_Rd = 15000 / 36942.77`)
  - Reference: `utilisation = 0.334824` (`hypot(V_y, V_z) / V_Rd = 12369.32 / 36942.77`)
- **Reading & verdict:** EN 1995-1-1 §6.1.7 specifies uniaxial `tau_d <= f_v,d`. For orthogonal shear components in a rectangular section, the maximum shear stress vector at the centroid has magnitude `1.5 * sqrt(V_y^2 + V_z^2) / (k_cr * b * h)` (also adopted as quadratic interaction in several national annexes). The library's linear sum is strictly conservative (up to 41.4% higher when `|V_y| = |V_z|`). **The library is overly conservative for biaxial shear; the Euclidean resultant is physically exact.**

---

### D9. Class 4 I-Section Minor-Axis Effective Modulus `W_eff,z` — **Reference was wrong; library is right**

- **Clause:** EN 1993-1-5 §4.3 / §4.4.
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "steel", "shape": {"I": {"flange": 16, "web": 55}}, "plates": {"tf": 10, "tw": 6},
    "area": 8500, "iy": 242694000, "iz": 57745740, "wy": 1386822.86, "wz": 354268.34,
    "avy": 6520, "avz": 1980, "fy": 235, "lengths": [4000, 4000], "alpha": [0.21, 0.34],
    "lateral": "Restrained", "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}}
  },
  "actions": [{"mz": 12500000}]
}
```
- **Values (`bending`, `EN1993-1-1 6.2.5`):**
  - CLI: `utilisation = 0.198644` (`mzrd = 62926504.63 N mm`, `W_eff,z = I_eff,z / (b/2)`)
  - Reference: `utilisation = 0.180949` (`mzrd = 69080236.71 N mm`, `W_eff,z = I_eff,z / (b/2 - b_f,rem)`)
- **Reading & verdict:** Both sides compute identical `I_eff,z` and `W_eff,y` (to 16 digits). Under minor-axis bending, the tension flange tip remains unreduced at `y = -b/2`, so the maximum extreme-fibre distance is the gross half-width `b/2`. Dividing `I_eff,z` by `b/2 - b_f,rem` ignores the tension extreme fibre and overstates `W_eff,z`. **The reference was wrong; the library is right.**

---

### D10. Concrete Column Minimum Eccentricity `e_0` Placement and Curvature Factor `c = 10` vs `pi^2` — **Historical comparison, superseded in §2**

- **Clause:** EN 1992-1-1 §5.8.8.2(1) Eq. (5.31), §5.8.8.2(4) Eq. (5.33), and §6.1(4).
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "concrete", "b": 300, "h": 400, "d": 350, "fck": 30, "fyk": 500,
    "bars": [[-100, -150, 490.87], [100, -150, 490.87], [-100, 150, 490.87], [100, 150, 490.87]],
    "column": {"lengths": [4000, 4000], "creep": 1.2, "rm": 1.0, "dz": 250}
  },
  "actions": [{"n": 2400000, "my": 15000000}]
}
```
- **Values (`strain compatibility`):**
  - CLI: `utilisation = 0.679619` (`total_y = 48.00e6`, `total_z = 48.00e6`, `M_2,y = 26.10e6`, `M_2,z = 33.98e6`)
  - Reference: `utilisation = 1.126393` (`total_y = 74.44e6`, `total_z = 82.43e6`, `M_2,y = 26.44e6`, `M_2,z = 34.43e6`)
- **Reading & verdict:** Two effects combine here:
  1. **Minimum eccentricity `e_0 = max(h/30, 20 mm)` (§6.1(4)):** The library applies `e_0` as a floor on total design moment, `M_Ed = max(|M_0Ed| + M_2, N_Ed * e_0)`, whereas the reference applied it before adding `M_2` (`max(|M_0Ed|, N_Ed * e_0) + M_2`). EN 1992-1-1 §6.1(4) is a ULS cross-section minimum eccentricity (distinct from first-order imperfections `e_i` in §5.2/§5.8.8.2(1)). **The reference was overly conservative; the library is right.**
  2. **Curvature factor `c` (§5.8.8.2(4)):** The library uses `c = 10` (explicitly recommended in EN 1992-1-1 §5.8.8.2(4) as `c = 10 (approx pi^2)`), whereas the reference used `c = pi^2 = 9.8696` (exact sinusoidal integral, 1.32% higher `M_2`). **The library follows the literal EN 1992-1-1 §5.8.8.2(4) recommendation.**

---

### D11. Steel Elastic Critical Moment `M_cr` Coefficients `C1, C2` — **Both published; library uses newer NCCI SN003a**

- **Clause:** EN 1993-1-1 §6.3.2.2; NCCI SN003a-EN-EU (2006) Table 2.2 vs ENV 1993-1-1:1992 Annex F Table F.1.2.
- **Minimal JSON input:**
```json
{
  "member": {
    "code": "steel", "shape": {"I": {"flange": 6.5, "web": 28}},
    "area": 5381, "iy": 83560000, "iz": 6038000, "wy": 557100, "wz": 80500,
    "avy": 3210, "avz": 2568, "fy": 355, "lengths": [5000, 5000], "alpha": [0.21, 0.34],
    "lateral": {"Rolled": {"alpha": 0.49, "critical": {"Computed": {"length": 5000, "k": 1, "kw": 1, "it": 200000, "iw": 1.2e11, "load": {"Midpoint": 150}}}}},
    "method": {"B": {"cmy": 1, "cmz": 1, "cmlt": 1}}
  },
  "actions": [{"my": 90000000}]
}
```
- **Values (`lateral`, `EN1993-1-1 6.3.2`):**
  - CLI: `utilisation = 1.043916` (`mcr = 103119509.93 N mm`, `chi_lt = 0.435929`)
  - Reference: `utilisation = 1.002306` (`mcr = 109456625.30 N mm`, `chi_lt = 0.454026`)
- **Reading & verdict:** EN 1993-1-1:2005 does not tabulate `C1, C2`. The library uses NCCI SN003a-EN-EU (2006) Table 2.2 (`Distributed: C1 = 1.127, C2 = 0.454`; `Midpoint: C1 = 1.348, C2 = 0.630`), whereas the reference used ENV 1993-1-1:1992 Annex F Table F.1.2 (`1.132/0.459` and `1.365/0.553`). On `UniformMoment` (including `k != 1, kw != 1`) and `Input` `M_cr`, agreement is exact to `1e-16`. **The library is right (uses the newer, authoritative, and slightly more conservative NCCI).**

---

## 4. Published Worked Examples (18 Cases)

All 18 worked examples in `tools/independent/worked_examples.py` were executed through the release CLI and compared against the independent reference.
The column rows WE-C3 to WE-C5 include the imperfection at both ends.
The other rows are from the original independent review.

| ID | Code | Source Citation | Governing CLI | Governing Ref | Abs Diff | Status |
|---|---|---|---:|---:|---:|---|
| `WE-S1` | Steel | EU RFCS NCCI SX001a-EN-EU (2006) | `1.315453` | `1.311392` | `4.06e-03` | Expl. by **D11** (`C1/C2`) |
| `WE-S2` | Steel | EU RFCS NCCI SX002a-EN-EU (2006) | `0.893641` | `0.893641` | `0.00e+00` | Exact match |
| `WE-S3` | Steel | ECCS TC8 Pub. No. 119 (2006) | `1.052441` | `1.052441` | `0.00e+00` | Exact match |
| `WE-S4` | Steel | ECCS TC8 Pub. No. 119 (2006) | `1.136613` | `1.136613` | `2.22e-16` | Exact match |
| `WE-S5` | Steel | Hollow Sections Worked Examples P374 (2008) | `0.901492` | `0.901492` | `0.00e+00` | Exact match |
| `WE-S6` | Steel | JRC Report EUR 25178 EN (2012) | `0.725264` | `0.725264` | `0.00e+00` | Exact match |
| `WE-C1` | Concrete | JRC Report EUR 26566 EN (2014) | `0.868439` | `0.868439` | `0.00e+00` | Exact match |
| `WE-C2` | Concrete | EC2 Worked Examples Report (2008) | `0.784094` | `0.784094` | `0.00e+00` | Exact match |
| `WE-C3` | Concrete | EC2 Worked Examples Report (2008) | `0.601618` | `0.601388` | `2.30e-04` | Expl. in **§2** (one imperfection per trial, block stress) |
| `WE-C4` | Concrete | JRC Report EUR 26566 EN (2014) | `0.891996` | `0.892226` | `2.30e-04` | Expl. in **§2** (one imperfection per trial, block stress) |
| `WE-C5` | Concrete | EC2 Worked Examples Report (2008) | `0.895568` | `0.914897` | `1.93e-02` | Expl. in **§2** (one imperfection per trial, block stress) |
| `WE-C6` | Concrete | JRC Report EUR 26566 EN (2014) | `0.832776` | `0.832776` | `1.11e-16` | Exact match |
| `WE-T1` | Timber | Timber Engineering Educ. Material TEM (2008) | `0.811089` | `0.811089` | `0.00e+00` | Exact match |
| `WE-T2` | Timber | Timber Engineering Educ. Material TEM (2008) | `0.699698` | `0.699698` | `0.00e+00` | Exact match |
| `WE-T3` | Timber | Eurocode 5 Design Handbook (2008) | `0.949718` | `0.949718` | `0.00e+00` | Exact match |
| `WE-T4` | Timber | Eurocode 5 Design Handbook (2008) | `0.668821` | `0.668821` | `0.00e+00` | Exact match |
| `WE-T5` | Timber | Timber Engineering Educ. Material TEM (2008) | `1.131037` | `1.196211` | `6.52e-02` | Expl. by **D3** (C16 `f_t,0,k`) |
| `WE-T6` | Timber | Eurocode 5 Design Handbook (2008) | `0.864000` | `0.864000` | `0.00e+00` | Exact match |

---

## 5. Invalid-Input Rejection Verification

All 9 invalid-input boundary tests were rejected by the CLI with exit code 1:
- Empty action list (`"empty envelope"`)
- Torsion on open I-section (`"closed section required"`)
- Class 4 CHS (`"class 4 requires effective properties"`)
- Concrete `f_ck > 50 MPa` (`"requires normal strength, d<h and vy=0"`)
- Concrete `cot(theta) > cot_max` (`"invalid strut angle"`)
- Timber `b > h` (`"major axis depth must be at least width"`)
- Steel plastic check with high shear (`"torsion or high shear requires elastic check"`)
- Steel plastic check on Class 3 section (`"requires compact section"`)
- Steel transverse LTB load without fork supports (`"transverse loads require fork supports"`)

---

## 6. Summary of Actionable Library Findings

1. **High priority (unconservative):** `D1` — Concrete linked shear `V_Rd,max` omits `alpha_cw` (EN 1992-1-1 §6.2.3(3) Eqs. 6.11aN–6.11cN), overstating capacity when `sigma_cp > 0.6 f_cd`.
2. **High priority (unconservative under current EN 338:2016):** `D3` — Solid timber grades use EN 338:2009 values (`C16 f_t,0,k = 10.0` vs `8.5 MPa`, 17.6% unconservative) without documenting the EN 338 edition.
3. **Medium priority (unconservative, minor):** `D4` — Glulam `GL28h` uses `f_t,0,g,k = 22.4` instead of `22.3 MPa` (EN 14080:2013 Table 4).
4. **Medium priority (conservative bug):** `D2` — Class 4 steel tension resistance (§6.2.3 Eq. 6.6) incorrectly uses `A_eff` instead of gross area `A`.
5. **Low priority (reporting / conservatism):** `D5` (high-shear elastic utilisation `u + rho` vs `u / (1 - rho)`), `D6` (elastic biaxial sum in §6.2.5 row), and `D8` (timber biaxial shear linear sum vs vector resultant).
