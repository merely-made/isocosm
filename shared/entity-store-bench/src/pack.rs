use serde::{Deserialize, Serialize};

use crate::KindId;
use crate::mix::{MASK, mix3};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pack {
    pub seed: u64,
    pub groups: u32,
    pub groups_a_site: u32,
    pub site_size: u32,
    pub least_kinds: usize,
    pub most_kinds: usize,
    pub member_mass: i64,
    pub kind_sets: KindSets,
    pub palette: usize,
    pub tracked: String,
    pub rates: Rates,
    #[serde(rename = "kind")]
    pub kinds: Vec<Kind>,
    #[serde(rename = "process")]
    pub processes: Vec<Process>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Rates {
    pub kind_change: f64,
    pub relocate: f64,
    pub carry: f64,
    pub fold: f64,
    pub turnover: f64,
    pub note: f64,
    pub attended_sites: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KindSets {
    Individual,
    Group,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kind {
    pub name: String,
    pub words: u8,
    pub share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Via {
    Each,
    Site,
    Carried,
    Members,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Process {
    pub name: String,
    pub via: Via,
    pub write: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read: Vec<String>,
    pub mul: i64,
    pub add: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub name: String,
    pub via: Via,
    pub write: KindId,
    pub read: Vec<KindId>,
    pub mul: i64,
    pub add: i64,
    pub script: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub pack: Pack,
    pub words: Vec<u8>,
    pub shares: Vec<f64>,
    pub everywhere: Vec<bool>,
    pub optional: Vec<KindId>,
    pub tracked: KindId,
    pub palettes: Vec<Vec<KindId>>,
    pub steps: Vec<Step>,
}

const PALETTE_SALT: u64 = 0x9A1E;

pub const MASS: KindId = 0;
pub const MOST_KINDS: usize = 64;

impl Plan {
    pub fn resolve(pack: Pack) -> Result<Self, String> {
        let find = |name: &str| {
            pack.kinds
                .iter()
                .position(|kind| kind.name == name)
                .and_then(|at| KindId::try_from(at).ok())
                .ok_or_else(|| format!("no kind named {name}"))
        };
        if pack.kinds.len() < 2 || pack.kinds[0].words != 1 {
            return Err("the first kind is the one-word mass".into());
        }
        if pack.kinds.len() > MOST_KINDS {
            return Err(format!("{} kinds, and the bench measures at most {MOST_KINDS}", pack.kinds.len()));
        }
        if pack.groups == 0 || pack.groups_a_site == 0 || pack.site_size == 0 {
            return Err("groups, groups_a_site and site_size are at least 1".into());
        }
        if let Some(kind) = pack.kinds.iter().find(|kind| kind.words == 0 || usize::from(kind.words) > crate::WIDEST) {
            return Err(format!("kind {} has {} words", kind.name, kind.words));
        }
        let mut steps = Vec::with_capacity(pack.processes.len());
        for process in &pack.processes {
            let write = find(&process.write)?;
            let read = process.read.iter().map(|name| find(name)).collect::<Result<Vec<_>, _>>()?;
            let reads_wanted = match process.via {
                Via::Each | Via::Site => 1..=3,
                Via::Carried => 1..=1,
                Via::Members => 0..=0,
            };
            if !reads_wanted.contains(&read.len()) {
                return Err(format!("process {} reads {} kinds", process.name, read.len()));
            }
            if process.via != Via::Members && write == MASS {
                return Err(format!("process {} writes mass", process.name));
            }
            if process.via != Via::Carried && read.contains(&write) {
                return Err(format!("process {} reads the kind it writes", process.name));
            }
            if (1..read.len()).any(|at| read[..at].contains(&read[at])) {
                return Err(format!("process {} reads a kind twice", process.name));
            }
            if process.script.is_some() && process.via != Via::Each {
                return Err(format!("process {} is scripted and not via each", process.name));
            }
            steps.push(Step {
                name: process.name.clone(),
                via: process.via,
                write,
                read,
                mul: process.mul,
                add: process.add,
                script: process.script.clone(),
            });
        }
        let words = pack.kinds.iter().map(|kind| kind.words).collect();
        let tracked = find(&pack.tracked)?;
        let shares: Vec<f64> = pack.kinds.iter().map(|kind| kind.share).collect();
        let everywhere: Vec<bool> = pack.kinds.iter().map(|kind| kind.share >= 1.0).collect();
        let optional: Vec<KindId> = (0..everywhere.len()).filter(|at| !everywhere[*at]).map(|at| at as KindId).collect();
        if optional.is_empty() {
            return Err("no kind is optional".into());
        }
        let palettes = (0..u64::from(pack.groups))
            .map(|group| {
                let mut palette: Vec<KindId> = (0..pack.palette as u64)
                    .map(|slot| optional[(mix3(pack.seed ^ PALETTE_SALT, group, slot) % optional.len() as u64) as usize])
                    .collect();
                palette.sort_unstable();
                palette.dedup();
                palette
            })
            .collect();
        if pack.least_kinds + pack.palette > pack.most_kinds {
            return Err("the palette does not fit between least_kinds and most_kinds".into());
        }
        Ok(Self { pack, words, shares, everywhere, optional, tracked, palettes, steps })
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        Self::resolve(toml::from_str(text).map_err(|error| error.to_string())?)
    }

    pub fn tracking(&self, kind: &str) -> Result<Self, String> {
        let mut pack = self.pack.clone();
        pack.tracked = kind.into();
        Self::resolve(pack)
    }
}

#[must_use]
pub fn script_text(mul: i64, add: i64) -> String {
    format!(
        "return function(rows, n, stride, width, tick)\n  for i = 0, n - 1 do\n    local base, sum = i * stride, tick\n    for j = width + 1, stride do sum = sum + rows[base + j] end\n    for j = 1, width do rows[base + j] = (rows[base + j] * {mul} + sum + {add} + j) & {MASK} end\n  end\nend\n"
    )
}

const CORE: [(&str, u8); 4] = [("mass", 1), ("pose", 3), ("vigor", 1), ("form", 2)];
const COMMON: usize = 10;
const RARE: usize = 36;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Band {
    Core,
    Common,
    Rare,
}

#[must_use]
pub fn generate(seed: u64, kind_sets: KindSets) -> Pack {
    let mut kinds: Vec<Kind> =
        CORE.iter().map(|&(name, words)| Kind { name: name.into(), words, share: 1.0 }).collect();
    for at in 0..COMMON {
        kinds.push(Kind { name: format!("common_{at:02}"), words: 1 + (at % 4) as u8, share: 0.35 });
    }
    for at in 0..RARE {
        kinds.push(Kind { name: format!("rare_{at:02}"), words: 1 + ((at * 7) % 4) as u8, share: 0.05 });
    }
    let pick = |salt: u64, from: usize, span: usize| from + (mix3(seed, salt, 0x51) % span as u64) as usize;
    let band = |band: Band, salt: u64| match band {
        Band::Core => pick(salt, 1, CORE.len() - 1),
        Band::Common => pick(salt, CORE.len(), COMMON),
        Band::Rare => pick(salt, CORE.len() + COMMON, RARE),
    };
    let mut processes = Vec::new();
    let mut add_process = |name: String, via: Via, at: u64, scripted: bool| {
        let salt = at * 16;
        let (write, first, second) = match at % 5 {
            0 => (1 + (at as usize / 5) % (CORE.len() - 1), Band::Core, Band::Common),
            1 => (band(Band::Common, salt), Band::Core, Band::Common),
            2 => (band(Band::Common, salt), Band::Core, Band::Rare),
            3 => (band(Band::Core, salt), Band::Common, Band::Rare),
            _ => (band(Band::Rare, salt), Band::Core, Band::Common),
        };
        let wanted = match via {
            Via::Members => 0,
            Via::Carried => 1,
            Via::Each | Via::Site => (1 + (mix3(seed, salt, 0x52) % 3) as usize).max(if second == Band::Rare { 2 } else { 1 }),
        };
        let mut read = Vec::new();
        let mut turn = 0;
        while read.len() < wanted {
            turn += 1;
            let candidate = match read.len() {
                0 => band(first, salt + turn),
                1 => band(second, salt + turn),
                _ => band(Band::Common, salt + turn),
            };
            if (candidate != write || via == Via::Carried) && !read.contains(&candidate) {
                read.push(candidate);
            }
        }
        let mul = 3 + 2 * (mix3(seed, salt, 0x53) % 4) as i64;
        let add = (mix3(seed, salt, 0x54) % 97) as i64;
        processes.push(Process {
            name,
            via,
            write: kinds[write].name.clone(),
            read: read.into_iter().map(|at| kinds[at].name.clone()).collect(),
            mul,
            add,
            script: scripted.then(|| script_text(mul, add)),
        });
    };
    for at in 0..10 {
        add_process(format!("native_{at:02}"), Via::Each, at, false);
    }
    for at in 0..10 {
        add_process(format!("scripted_{at:02}"), Via::Each, 10 + at, true);
    }
    for at in 0..3 {
        add_process(format!("site_{at:02}"), Via::Site, 20 + at, false);
    }
    for at in 0..4 {
        add_process(format!("carried_{at:02}"), Via::Carried, 23 + at, false);
    }
    for at in 0..3 {
        add_process(format!("members_{at:02}"), Via::Members, 27 + at, false);
    }
    Pack {
        seed,
        groups: 64,
        groups_a_site: 8,
        site_size: 500,
        least_kinds: 6,
        most_kinds: 12,
        member_mass: 1000,
        kind_sets,
        palette: if kind_sets == KindSets::Group { 4 } else { 0 },
        tracked: CORE[1].0.into(),
        rates: Rates {
            kind_change: 0.05,
            relocate: 0.005,
            carry: 0.005,
            fold: 0.005,
            turnover: 0.005,
            note: 0.001,
            attended_sites: 0.1,
        },
        kinds,
        processes,
    }
}
