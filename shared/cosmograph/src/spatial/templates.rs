use super::*;
use crate::{simulation::Genesis, terrain::View};
use isometer_space::{places::{Places, Rules as PlaceRules}, volume::Volume};

pub const VERSION: u32 = 1;
pub const STANDS: usize = 4;
const APART: i64 = 4;
const STRIDE: i64 = 2;
const REACH: i64 = 12;
const WINDOW_HALF: i64 = 16;
const DEPTH: i64 = 8;
const EYE: [i64; 3] = [0, 1, 0];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    pub at: [i64; 3], pub yaw: Yaw,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<Id>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub feet: BTreeMap<isometer_core::PartId, [i64; 3]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crossing {
    pub from: Id, pub to: Id, pub stand: Stand,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<Border>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Templates {
    pub version: u32,
    pub window: Window,
    pub places: isometer_space::places::Rules,
    pub eye: [i64; 3],
    pub stands: BTreeMap<Id, Vec<Stand>>,
    pub crossings: Vec<Crossing>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub foraging: BTreeMap<Key, super::foraging::Foraging>,
    #[serde(default, skip_serializing_if = "zero")]
    pub body_spacing: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walking: Option<embodiment::Walking>,
}
fn zero(value: &u32) -> bool { *value == 0 }

impl Templates {
    pub fn validate(&self, genesis: &Genesis) -> Result<()> {
        if self.walking.is_some_and(|r| self.version < 4 || !r.valid()) {
            return Err("weight transfers need bounded articulated walking rules".into());
        }
        if !matches!(self.version, VERSION | 2 | 3 | 4 | 5 | 6 | embodiment::BANDS | embodiment::RETRY_STANDS) || self.window.max[0] <= self.window.min[0]
            || self.window.max[1] <= self.window.min[1] || self.window.depth <= 0 {
            return Err("unsupported or empty spatial templates".into());
        }
        let inside = |stand: &Stand| (0..2).all(|k| stand.at[2 * k] >= self.window.min[k] && stand.at[2 * k] < self.window.max[k]);
        if self.stands.iter().any(|(site, stands)| !genesis.sites.contains_key(site)
            || stands.len() > if self.version >= 5 { 256 } else { STANDS } || !stands.iter().all(inside)) {
            return Err("spatial template stands name an absent site or leave the window".into());
        }
        let mut actors = BTreeSet::new();
        for (&site, stands) in &self.stands { for stand in stands {
            if self.version == 1 && stand.actor.is_some() { return Err("legacy stand has an actor binding".into()); }
            if self.version >= 2 && stand.actor.is_none_or(|id| !actors.insert(id)
                || genesis.population.get(id).is_none_or(|e| e.body.is_none() || e.resident_site() != Some(site))) {
                return Err("whole-body stand has no unique native resident".into());
            }
        } }
        super::foraging::validate(self, &genesis.rules)?;
        let mut crossed = BTreeSet::new();
        for crossing in &self.crossings {
            if !crossed.insert((crossing.from, crossing.to, crossing.border)) {
                return Err("spatial template crossings repeat a route".into());
            }
            let routed = genesis.sites.get(&crossing.from).is_some_and(|site| site.routes.iter()
                .any(|r| r.to == crossing.to && (crossing.border.is_none() || r.border == crossing.border)));
            let stood = if crossing.border.is_some() { inside(&crossing.stand) && genesis.contains_site(crossing.to) }
                else { self.stands.get(&crossing.to).is_some_and(|stands| stands.contains(&crossing.stand)) };
            if !routed || !stood {
                return Err("spatial template arrival names no native route or stand".into());
            }
        }
        Ok(())
    }

    pub fn declare(genesis: &mut Genesis) -> Result<()> {
        let Some(founding) = genesis.founding.as_ref() else { return Ok(()); };
        if founding.map.is_none() || founding.bodies.is_none() { return Ok(()); }
        Self::declare_footprint(genesis)
    }

    pub fn declare_footprint(genesis: &mut Genesis) -> Result<()> {
        let seed = genesis.seed;
        let places = PlaceRules::default();
        let view = View::of(genesis)?;
        let side = view.footprint.side as i64;
        let (mid, half) = (side / 2, WINDOW_HALF.min(side / 2).max(1));
        let window = Window { min: [(mid - half).max(0); 2], max: [(mid + half).min(side); 2], depth: DEPTH };
        let mut stands = BTreeMap::new();
        for &site in genesis.sites.keys() {
            let volume = Volume::paged(&view, site, window.min, window.max, window.depth, &[])?;
            stands.insert(site, stands_of(&volume, places, seed, site, [(volume.min[0] + volume.max[0]) / 2; 2], STANDS)?);
        }
        let mut crossings = Vec::new();
        for (&from, site) in &genesis.sites {
            for r in &site.routes {
                let stand = match r.border {
                    Some(b) => {
                        let volume = Volume::paged(&view, r.to, window.min, window.max, window.depth, &[])?;
                        let at = entering(&window, b.enters, APART);
                        stands_of(&volume, places, seed, r.to, at, 1)?.into_iter().next()
                    }
                    None => stands.get(&r.to).and_then(|s| s.first()).cloned(),
                };
                if let Some(stand) = stand { crossings.push(Crossing { from, to: r.to, stand, border: r.border }); }
            }
        }
        genesis.rules.spatial_templates = Some(Templates { version: VERSION, window, places, eye: EYE,
            stands, crossings, foraging: BTreeMap::new(), body_spacing: 0, walking: None });
        Ok(())
    }
}

fn stands_of(volume: &Volume, rules: PlaceRules, seed: u64, site: Id, centre: [i64; 2], limit: usize)
    -> Result<Vec<Stand>> {
    let m = volume.materials;
    let clear = |cell: [i64; 3]| volume.holds(cell[0], cell[2]) && cell[1] >= volume.datum
        && cell[1] < volume.ceiling() && volume.material(cell).is_some_and(|c| c == m.air);
    let root_in = |x, z| -> Option<[i64; 3]> {
        let top = volume.surface(x,z)?;
        let ground = volume.material([x, top, z]).filter(|&c| c != m.water)?;
        (ground != m.air && top + 1 + EYE[1] < volume.ceiling()).then_some([x, top + 1, z])
    };
    let [cx, cz] = centre;
    let mut places: Option<Places> = None;
    let mut found: Vec<Stand> = Vec::new();
    for ring in (0..=REACH.min((volume.max[0] - volume.min[0]) / 2)).step_by(STRIDE as usize) {
        for x in (cx - ring..=cx + ring).step_by(STRIDE as usize) {
            for z in (cz - ring..=cz + ring).step_by(STRIDE as usize) {
                if found.len() >= limit { return Ok(found); }
                if (x - cx).abs().max((z - cz).abs()) != ring || !volume.holds(x, z)
                    || found.iter().any(|s| (s.at[0] - x).abs().max((s.at[2] - z).abs()) < APART) { continue; }
                let Some(root) = root_in(x, z) else { continue; };
                let eye = [root[0] + EYE[0], root[1] + EYE[1], root[2] + EYE[2]];
                if !clear(root) || !clear(eye) { continue; }
                if places.is_none() { places = Some(Places::derive(volume, rules)?); }
                let patch = places.as_ref().and_then(|p| p.place_at(root));
                if patch.is_some() && patch == places.as_ref().and_then(|p| p.place_at(eye)) {
                    let quarters = crate::draw(seed, "stand-yaw", &[site, (x as u64) << 20 ^ z as u64]) % 4;
                    found.push(Stand { at: root, yaw: (0..quarters).fold(Yaw::Zero, |y, _| y.compose(Yaw::Quarter)), actor: None , feet: Default::default() });
                }
            }
        }
    }
    Ok(found)
}

pub fn entering(window: &Window, enters: u8, inset: i64) -> [i64; 2] {
    let (lo, hi) = (window.min, [window.max[0] - 1, window.max[1] - 1]);
    let mid = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2];
    let inset = inset.min((hi[0] - lo[0]) / 2).min((hi[1] - lo[1]) / 2).max(0);
    match enters % 4 {
        0 => [mid[0], lo[1] + inset],
        1 => [hi[0] - inset, mid[1]],
        2 => [mid[0], hi[1] - inset],
        _ => [lo[0] + inset, mid[1]],
    }
}
