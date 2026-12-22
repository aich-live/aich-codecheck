//! Member checks in N, mm and MPa. Compression is positive.
//! Each action record is a concurrent set at one station.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
mod block;
mod classification;
mod column;
pub mod concrete;
pub mod plate;
mod profile;
mod shell;
pub mod steel;
pub mod timber;
pub mod walls;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub member: Member,
    pub actions: Vec<Action>,
    #[serde(default)]
    pub annex: Annex,
}
#[derive(Deserialize)]
#[serde(tag = "code", rename_all = "lowercase")]
pub enum Member {
    Steel(steel::Steel),
    Concrete(concrete::Concrete),
    Timber(timber::Timber),
    Slab(plate::Slab),
    Pad(plate::Pad),
    Masonry(walls::Masonry),
    Wall(walls::Wall),
    Footing(plate::Footing),
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Action {
    pub n: f64,
    pub vy: f64,
    pub vz: f64,
    pub my: f64,
    pub mz: f64,
    pub t: f64,
    pub slab: Option<plate::SlabLoad>,
    pub pad: Option<plate::PadLoad>,
    pub masonry: Option<walls::MasonryLoad>,
    pub wall: Option<walls::WallLoad>,
    pub footing: Option<plate::FootingLoad>,
}
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Annex {
    pub m0: f64,
    pub m1: f64,
    pub m2: f64,
    pub gamma_c: f64,
    pub gamma_s: f64,
    pub alpha_cc: f64,
    pub solid: f64,
    pub glulam: f64,
    pub beta_lt: f64,
    pub lambda_lt0: f64,
    pub kcr: f64,
    pub cot_max: f64,
    pub crdc: f64,
    pub vrd_max_factor: f64,
    pub max_span_k: Option<f64>,
    pub max_stress_factor: Option<f64>,
}
impl Default for Annex {
    fn default() -> Self {
        Self {
            m0: 1.,
            m1: 1.,
            m2: 1.25,
            gamma_c: 1.5,
            gamma_s: 1.15,
            alpha_cc: 1.,
            solid: 1.3,
            glulam: 1.25,
            beta_lt: 0.75,
            lambda_lt0: 0.4,
            kcr: 0.67,
            cot_max: 2.5,
            crdc: 0.18,
            vrd_max_factor: 0.4,
            max_span_k: None,
            max_stress_factor: None,
        }
    }
}
#[derive(Serialize, Debug)]
pub struct Check {
    pub station: usize,
    pub name: &'static str,
    pub clause: &'static str,
    pub utilisation: f64,
    pub pass: bool,
    pub values: std::collections::BTreeMap<&'static str, f64>,
}
#[derive(Serialize, Debug)]
pub struct Report {
    pub utilisation: f64,
    pub pass: bool,
    pub governing: usize,
    pub checks: Vec<Check>,
}
type Result<T = ()> = std::result::Result<T, String>;
fn require(test: bool, msg: &str) -> Result {
    if test {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn positive(v: &[f64]) -> Result {
    require(
        v.iter().all(|x| x.is_finite() && *x > 0.),
        "expected positive finite values",
    )
}
struct Rows<'a> {
    station: usize,
    checks: &'a mut Vec<Check>,
}
impl Rows<'_> {
    fn add(
        &mut self,
        name: &'static str,
        clause: &'static str,
        u: f64,
        data: &[(&'static str, f64)],
    ) -> Result {
        require(
            u.is_finite() && u >= 0. && data.iter().all(|v| v.1.is_finite()),
            "invalid resistance or demand",
        )?;
        self.checks.push(Check {
            station: self.station,
            name,
            clause,
            utilisation: u,
            pass: u <= 1.,
            values: data.iter().copied().collect(),
        });
        Ok(())
    }
}
fn validate(g: &Annex) -> Result {
    positive(&[
        g.m0,
        g.m1,
        g.m2,
        g.gamma_c,
        g.gamma_s,
        g.alpha_cc,
        g.solid,
        g.glulam,
        g.beta_lt,
        g.lambda_lt0,
        g.kcr,
        g.cot_max,
        g.crdc,
        g.vrd_max_factor,
        g.max_span_k.unwrap_or(1.),
        g.max_stress_factor.unwrap_or(1.),
    ])
}
pub fn check(input: &Input) -> Result<Report> {
    envelope(input).map_err(|e| match input.member {
        Member::Masonry(_) | Member::Wall(_) | Member::Footing(_) => format!("not assessed: {e}"),
        _ => e,
    })
}
fn envelope(input: &Input) -> Result<Report> {
    let g = &input.annex;
    validate(g)?;
    let mut checks = vec![];
    for (station, a) in input.actions.iter().enumerate() {
        station_check(input, a, station, &mut checks)?;
    }
    let governing = (0..checks.len())
        .max_by(|&i, &j| checks[i].utilisation.total_cmp(&checks[j].utilisation))
        .ok_or("empty envelope")?;
    let utilisation = checks[governing].utilisation;
    Ok(Report {
        utilisation,
        pass: utilisation <= 1.,
        governing,
        checks,
    })
}
fn station_check(input: &Input, a: &Action, station: usize, checks: &mut Vec<Check>) -> Result {
    let g = &input.annex;
    require(
        a.t == 0. || matches!(input.member, Member::Steel(_)),
        "torsion requires separate verification",
    )?;
    require(
        [a.n, a.vy, a.vz, a.my, a.mz, a.t]
            .iter()
            .all(|x| x.is_finite()),
        "invalid action",
    )?;
    let r = &mut Rows { station, checks };
    require(
        (a.slab.is_some() == matches!(input.member, Member::Slab(_)))
            && (a.pad.is_some() == matches!(input.member, Member::Pad(_))),
        "action must match member",
    )?;
    let nested = [a.masonry.is_some(), a.wall.is_some(), a.footing.is_some()];
    let expected = [
        matches!(input.member, Member::Masonry(_)),
        matches!(input.member, Member::Wall(_)),
        matches!(input.member, Member::Footing(_)),
    ];
    require(
        nested == expected,
        "missing or mismatched masonry, wall or footing action",
    )?;
    if nested.contains(&true) || a.slab.is_some() || a.pad.is_some() {
        require(
            [a.n, a.my, a.mz, a.vy, a.vz] == [0.; 5],
            if nested.contains(&true) {
                "place all actions inside the matching load object"
            } else {
                "place all plate actions inside slab or pad"
            },
        )?;
    }
    match &input.member {
        Member::Steel(s) => s.run(a, g, r, &input.actions)?,
        Member::Concrete(c) => c.run(a, g, r)?,
        Member::Timber(t) => t.run(a, g, r)?,
        Member::Slab(s) => s.run(a.slab.as_ref().ok_or("missing slab")?, g, r)?,
        Member::Pad(p) => p.run(a.pad.as_ref().ok_or("missing pad")?, g, r)?,
        Member::Masonry(m) => m.run(a.masonry.as_ref().ok_or("missing masonry")?, r)?,
        Member::Wall(w) => w.run(a.wall.as_ref().ok_or("missing wall")?, g, r)?,
        Member::Footing(f) => f.run(a.footing.as_ref().ok_or("missing footing")?, g, r)?,
    }
    Ok(())
}
pub fn json(input: &str) -> Result<String> {
    let model = serde_json::from_str(input).map_err(|e| {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(input) {
            if matches!(
                v["member"]["code"].as_str(),
                Some("wall" | "footing" | "masonry")
            ) {
                return format!("not assessed: {e}");
            }
        }
        e.to_string()
    })?;
    serde_json::to_string(&check(&model)?).map_err(|e| e.to_string())
}
