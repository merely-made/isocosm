use crate::{
    Result, anatomy,
    development::lineage_soma,
    rules::*,
    schema::*,
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod catalogue;
mod embodiment;
mod feeding;
mod map;
mod proportions;
mod rooted;
mod tips;
pub(crate) use embodiment::{embody, embody_within};
pub use tips::tips;
pub use map::BodyMap;
pub(crate) use catalogue::growth::{BOUNDS as GROWTH_BOUNDS, OPERATORS as GROWTH_OPERATORS, Sampler as GrowthSampler};

pub const BROOD: &str = "strategy:brood";
pub const EGG: &str = "strategy:egg";
pub const BUD: &str = "strategy:bud";
pub const SEMELPAROUS: &str = "life:semelparous";
pub const MILK: &str = "care:milk";
pub const MOUTHFULS: &str = "care:mouthfuls";
pub const PROVISION_FIRST: &str = "growth:provision-first";
pub const CAPITAL: &str = "breeding:capital";
pub const TRAITS: [&str; 10] = [
    BROOD,
    EGG,
    BUD,
    SEMELPAROUS,
    MILK,
    MOUTHFULS,
    PROVISION_FIRST,
    CAPITAL,
    crate::harm::FRAGMENT,
    crate::harm::HEAL,
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bodies {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub founding: Option<Key>,
    pub variance: [u8; 2],
    pub absence: [u32; 2],
    pub clutch: [u32; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub roster: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proportions: bool,
    #[serde(default, skip_serializing_if = "unset")]
    pub limb_scale: [u8; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub grazing: bool,
    #[serde(default, skip_serializing_if = "unset")]
    pub hazard: [u64; 2],
    #[serde(default, skip_serializing_if = "unset")]
    pub wound: [u32; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rest: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sensing: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub canopy_growth: bool,
    #[serde(default, skip_serializing_if = "unset")]
    pub fixing_budget: u32,
    #[serde(default, skip_serializing_if = "unset")]
    pub smell: [u64; 2],
}

fn unset<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

impl Default for Bodies {
    fn default() -> Self {
        Self {
            founding: None,
            variance: [1, 2],
            absence: [12, 12],
            clutch: [1, 4],
            roster: false,
            proportions: false,
            limb_scale: [0, 0],
            grazing: true,
            hazard: [0, 0],
            wound: [0, 0],
            rest: false,
            sensing: true,
            canopy_growth: false,
            fixing_budget: 0,
            smell: crate::senses::SMELL,
        }
    }
}

impl Bodies {
    pub fn check(&self) -> Result<()> {
        let ordered = self.variance[0] <= self.variance[1]
            && self.absence[0] <= self.absence[1]
            && self.clutch[0] <= self.clutch[1]
            && self.hazard[0] <= self.hazard[1]
            && self.hazard[1] <= MAX_DRAW
            && self.wound[0] <= self.wound[1];
        if !ordered || self.absence[0] == 0 || self.clutch[0] == 0
            || (self.limb_scale != [0,0] && !(1..=2).contains(&self.limb_scale[0]))
            || (self.limb_scale != [0,0] && (self.limb_scale[1] < self.limb_scale[0] || self.limb_scale[1] > 2)) {
            return Err("body bounds outside the declared generator domain".into());
        }
        if self.hazard[1] > 0 && self.wound[0] == 0 {
            return Err("a hazard that hits for no cells".into());
        }
        if self.sensing && (self.smell[0] == 0 || self.smell[0] > self.smell[1]) {
            return Err("a smell radius outside its bounds".into());
        }
        Ok(())
    }

    fn drawn_hazard(&self, seed: u64, among: BTreeSet<Key>) -> Option<Process> {
        if self.hazard[1] == 0 || among.is_empty() {
            return None;
        }
        let pick = |domain: &str, r: [u64; 2]| r[0] + crate::draw(seed, domain, &[0]) % (r[1] - r[0] + 1);
        let rate = pick("body-hazard", self.hazard) as i64;
        let cells = pick("body-wound-cells", self.wound.map(u64::from));
        Some(crate::harm::hazard::process(rate, cells, among))
    }
}

pub fn default_kinds() -> BTreeMap<Key, Template> {
    let palette = &crate::datasheet::sheets()
        .founding(crate::datasheet::native::default_founding())
        .expect("the default founding")
        .palette;
    crate::datasheet::native::kinds(palette).unwrap_or_else(|why| panic!("{why}"))
}

fn kind(name: &str) -> Key {
    format!("kind:{name}")
}

fn bare(segments: u8, segment: &str) -> Tagma {
    Tagma {
        chain: Vec::new(),
        segments,
        segment: kind(segment),
        bears: None,
        per_segment: 0,
        parent: None,
        anchor: Anchor::Tip,
        facing: Facing::Back,
        socket: Facing::Right,
        variance: None,
        symmetry: None,
        harden: None,
        pool: None,
        slot: None,
    }
}

fn bearing(segments: u8, segment: &str, borne: &str, per: u8, socket: Facing) -> Tagma {
    Tagma {
        chain: Vec::new(),
        bears: Some(kind(borne)),
        per_segment: per,
        socket,
        ..bare(segments, segment)
    }
}

const FLANK: Facing = Facing::Right;
const LIT: Facing = Facing::Above;
const MOUTH: Facing = Facing::Below;

pub fn drawn(seed: u64, index: u64, producer: bool, b: &Bodies) -> Recipe {
    let span = if producer { ([1, 3], [4, 11]) } else { ([1, 4], [1, 6]) };
    drawn_within(seed, index, producer, b, span)
}

pub(crate) fn drawn_within(seed: u64, index: u64, producer: bool, b: &Bodies, span: ([u64; 2], [u64; 2])) -> Recipe {
    let r = |domain: &str, k: u64| crate::draw(seed, domain, &[index, k]);
    let ([t0, t1], [s0, s1]) = span;
    let stretches = t0 + r("recipe-stretches", 0) % (t1 - t0 + 1);
    let fixing = r("recipe-fixing", 0) % stretches;
    let mut tagmata = vec![];
    let mut limbed = false;
    for s in 0..stretches {
        let segments = (s0 + r("recipe-segments", s) % (s1 - s0 + 1)) as u8;
        let borne = match producer {
            true => (s == fixing || r("recipe-plate", s) % 3 == 0).then_some(("frond", LIT)),
            false => match r("recipe-appendage", s) % 6 {
                0 | 1 => {
                    limbed = true;
                    Some(("rod", FLANK))
                },
                2 if s == 0 => Some(("eye", FLANK)),
                _ => None,
            },
        };
        let per = 1 + u8::from(r("recipe-pair", s) % 8 == 0);
        tagmata.push(match borne {
            Some((k, socket)) => bearing(segments, "block", k, per, socket),
            None => bare(segments, "block"),
        });
    }
    let head = match producer {
        true => bare(1, "block"),
        false => bearing(1, "block", if limbed && !b.grazing { "rod" } else { "block" }, 1, MOUTH),
    };
    tagmata.insert(0, head);
    let [v0, v1] = b.variance;
    let variance = v0 + (r("recipe-variance", 0) % (u64::from(v1 - v0) + 1)) as u8;
    let [a0, a1] = b.absence;
    let one_in = a0 + (r("recipe-absence", 0) % (u64::from(a1 - a0) + 1)) as u32;
    Recipe {
        tagmata,
        variance,
        absence: [1, one_in],
        riff: [0, 1],
        vary: [0, 1],
    }
}

pub fn roster() -> Vec<(String, bool, Recipe)> {
    let founding = crate::datasheet::native::default_founding();
    crate::datasheet::native::founding(founding).unwrap_or_else(|why| panic!("{why}"))
}

pub fn reproducing(kinds: &mut BTreeMap<Key, Template>, recipe: &mut Recipe) -> Result<()> {
    let root = recipe.tagmata[0].segment.clone();
    let name = format!("{root}-reproducing");
    if !kinds.contains_key(&name) {
        let mut t = kinds
            .get(&root)
            .ok_or(format!("an unknown root kind {root}"))?
            .clone();
        let fullest = t
            .cells
            .iter()
            .max_by_key(|(_, n)| **n)
            .map(|(f, _)| f.clone());
        if let Some(f) = fullest {
            let n = t.cells.get_mut(&f).expect("found above");
            *n -= 1;
            if *n == 0 {
                t.cells.remove(&f);
            }
        }
        t.cells.insert(anatomy::REPRODUCE.into(), 1);
        kinds.insert(name.clone(), t);
    }
    recipe.tagmata[0].segment = name;
    Ok(())
}

pub fn life(seed: u64, index: u64, b: &Bodies) -> (BTreeSet<Key>, u32, bool) {
    let r = |domain: &str| crate::draw(seed, domain, &[index]);
    let mut traits = BTreeSet::new();
    let strategies = 1 + r("life-strategies") % 7;
    for (bit, key) in [(1, BROOD), (2, EGG), (4, BUD)] {
        if strategies & bit != 0 {
            traits.insert(key.into());
        }
    }
    for (domain, key) in [
        ("life-order", PROVISION_FIRST),
        ("life-capital", CAPITAL),
        ("life-semelparity", SEMELPAROUS),
        ("life-fragment", crate::harm::FRAGMENT),
        ("life-heal", crate::harm::HEAL),
    ] {
        if r(domain) % 2 == 1 {
            traits.insert(key.into());
        }
    }
    match r("life-care") % 3 {
        1 => traits.insert(MILK.into()),
        2 => traits.insert(MOUTHFULS.into()),
        _ => false,
    };
    let anamorphic = r("life-anamorphic") % 2 == 1;
    let [c0, c1] = b.clutch;
    let clutch = c0 + (r("life-clutch") % (u64::from(c1 - c0) + 1)) as u32;
    (traits, clutch, anamorphic)
}
