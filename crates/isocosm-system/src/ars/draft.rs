use super::records::{Records, Trait};
use super::rules::{ability_cap, ability_xp, art_xp, score, spend_for, with_affinity};
mod spells;
mod traits;
pub use traits::allows;
pub use crate::pf2e::draft::{Choice, Draft, Made, Opt, Progress, Slot};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub id: String,
    pub target: Option<String>,
    pub points: u32,
    pub flaw: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Build {
    pub kind: String,
    pub house: Option<String>,
    pub traits: Vec<Taken>,
    pub characteristics: BTreeMap<String, i64>,
    pub age: u32,
    pub xp: BTreeMap<String, u32>,
    pub spells: Vec<String>,
    pub levels: BTreeMap<String, u32>,
}

impl Build {
    pub fn has(&self, id: &str) -> bool {
        self.traits.iter().any(|t| t.id == id)
    }
    pub fn for_target(&self, id: &str, target: &str) -> bool {
        self.traits.iter().any(|t| t.id == id && t.target.as_deref() == Some(target))
    }
    fn points(&self, flaw: bool) -> u32 {
        self.traits.iter().filter(|t| t.flaw == flaw).map(|t| t.points).sum()
    }
    pub fn affinity(&self, id: &str) -> bool {
        self.for_target("affinity-with-ability", id) || self.for_target("affinity-with-art", id)
    }
    pub fn ability(&self, id: &str) -> u32 {
        score(self.xp.get(id).copied().unwrap_or(0), ability_xp)
    }
    pub fn art(&self, id: &str) -> u32 {
        score(self.xp.get(id).copied().unwrap_or(0), art_xp)
    }
    pub fn magus(&self) -> bool {
        self.kind == "magus"
    }
    pub fn level(&self, r: &Records, spell: &str) -> u32 {
        self.levels.get(spell).copied().or_else(|| r.spell(spell).map(|s| s.level)).unwrap_or(0)
    }
    pub fn count_of(&self, id: &str, target: Option<&str>) -> usize {
        self.traits.iter().filter(|t| t.id == id && (target.is_none() || t.target.as_deref() == target)).count()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walked {
    pub build: Build,
    pub made: Vec<Made>,
    pub progress: Progress,
}

enum Stop {
    Pending(Slot),
    Bad(String),
}

struct Walk<'a> {
    r: &'a Records,
    choices: &'a [Choice],
    at: usize,
    build: Build,
    made: Vec<Made>,
}

fn opt(value: &str, label: impl Into<String>, summary: impl Into<String>, refused: Option<String>) -> Opt {
    Opt { value: value.into(), label: label.into(), summary: summary.into(), refused }
}

const DONE: &str = "done";
const AGES: [u32; 5] = [20, 25, 30, 35, 40];

impl Walk<'_> {
    fn take(&mut self, slot: Slot) -> Result<String, Stop> {
        let Some(choice) = self.choices.get(self.at) else { return Err(Stop::Pending(slot)) };
        if choice.slot != slot.id {
            return Err(Stop::Bad(format!("saved choice {} does not answer {}", choice.slot, slot.title)));
        }
        let o = slot.options.iter().find(|o| o.value == choice.value)
            .ok_or_else(|| Stop::Bad(format!("{} is not an option for {}", choice.value, slot.title)))?;
        self.at += 1;
        self.made.push(Made { slot: slot.id.clone(), kind: slot.kind, title: slot.title.clone(),
            value: o.value.clone(), label: o.label.clone(), summary: o.summary.clone() });
        Ok(choice.value.clone())
    }

    fn saved_next(&self, slot: &str) -> bool {
        self.choices.get(self.at).is_some_and(|choice| choice.slot == slot)
    }

    fn slot(id: &str, kind: &'static str, title: impl Into<String>, options: Vec<Opt>) -> Slot {
        Slot { id: id.into(), kind, title: title.into(), options }
    }

    fn run(&mut self) -> Result<(), Stop> {
        let r = self.r;
        let kind = self.take(Self::slot("type", "type", "Character type", vec![
            opt("magus", "Magus", "A Hermetic wizard of the Order.", None),
            opt("companion", "Companion", "A major character without the Gift of the Order.", None),
            opt("grog", "Grog", "A minor character of the covenant.", None),
        ]))?;
        self.build.kind = kind.clone();
        for t in r.virtues.iter().filter(|t| t.automatic && t.types.contains(&kind)) {
            self.build.traits.push(Taken { id: t.id.clone(), target: None, points: 0, flaw: false });
        }
        if self.build.magus() {
            self.house()?;
        }
        self.virtues()?;
        self.characteristics()?;
        let ages: Vec<u32> = match kind.as_str() {
            "magus" => r.rules.magus_ages.clone(),
            "grog" => r.rules.grog_ages.clone(),
            _ => AGES.to_vec(),
        };
        let ages = ages.iter().map(|a| opt(&a.to_string(), format!("{a} years old"), "", None)).collect();
        self.build.age = self.take(Self::slot("age", "age", "Starting age", ages))?.parse().map_err(|_| Stop::Bad("age".into()))?;
        self.build.xp.insert("living-language".into(), r.rules.native_language_xp);
        let childhood: Vec<String> = r.abilities.iter().filter(|a| a.childhood).map(|a| a.id.clone()).collect();
        self.spend("childhood", "Early childhood", r.rules.childhood_xp, &childhood, false)?;
        for ability in self.granted() {
            let xp = self.build.xp.entry(ability).or_default();
            *xp = (*xp).max(ability_xp(1));
        }
        let mut years = self.build.age.saturating_sub(r.rules.childhood_years);
        if self.build.magus() {
            years = years.saturating_sub(r.rules.apprenticeship_years);
        }
        let yearly = self.build.traits.iter().filter_map(|t| r.trait_(&t.id).and_then(|t| t.later_life))
            .next().unwrap_or(r.rules.later_life_xp_per_year);
        let learnable = self.learnable(false);
        self.spend("later-life", "Later life", years * yearly, &learnable, false)?;
        let pools: Vec<&Trait> = r.virtues.iter().chain(&r.flaws)
            .filter(|t| t.pool.is_some() && self.build.has(&t.id)).collect();
        for t in pools {
            let pool = t.pool.as_ref().unwrap();
            let granted = self.granted();
            let allowed: Vec<String> = r.abilities.iter()
                .filter(|a| pool.kinds.contains(&a.kind) || pool.abilities.contains(&a.id))
                .filter(|a| !a.gift || self.build.has("the-gift"))
                .filter(|a| a.kind != "supernatural" || granted.contains(&a.id))
                .map(|a| a.id.clone()).collect();
            self.spend(&format!("bonus-{}", t.id), "bonus", pool.xp, &allowed, false)?;
        }
        if self.build.magus() {
            let mut allowed = self.learnable(true);
            allowed.extend(r.arts.iter().map(|a| a.id.clone()));
            let bonus = self.sum(|t| t.apprenticeship_xp);
            let xp = (i64::from(r.rules.apprenticeship_xp) + bonus).max(0) as u32;
            self.spend("apprenticeship", "Apprenticeship", xp, &allowed, true)?;
            self.spells()?;
        }
        Ok(())
    }

    fn sum(&self, of: impl Fn(&Trait) -> i64) -> i64 {
        self.build.traits.iter().filter_map(|t| self.r.trait_(&t.id)).map(of).sum()
    }

    fn granted(&self) -> Vec<String> {
        self.build.traits.iter().filter_map(|t| self.r.trait_(&t.id)).flat_map(|t| t.grants.clone()).collect()
    }

    fn learnable(&self, apprenticed: bool) -> Vec<String> {
        let opened: Vec<&str> = self.build.traits.iter()
            .filter_map(|t| self.r.trait_(&t.id).and_then(|t| t.opens.as_deref())).collect();
        let granted = self.granted();
        self.r.abilities.iter()
            .filter(|a| if a.kind == "supernatural" { granted.contains(&a.id) }
                else { a.kind == "general" || apprenticed || opened.contains(&a.kind.as_str()) || granted.contains(&a.id) })
            .filter(|a| !a.gift || self.build.has("the-gift"))
            .map(|a| a.id.clone()).collect()
    }

    fn characteristics(&mut self) -> Result<(), Stop> {
        let r = self.r;
        let budget = r.rules.characteristic_points + self.sum(|t| t.characteristic_points);
        let mut bought: BTreeMap<String, i64> = BTreeMap::new();
        for c in &r.characteristics {
            let spent: i64 = bought.values().map(|v| r.rules.characteristic_costs[&v.to_string()]).sum();
            let left = budget - spent;
            let great = self.build.count_of("great-characteristic", Some(&c.id)) as i64;
            let poor = self.build.count_of("poor-characteristic", Some(&c.id)) as i64;
            let mut options = Vec::new();
            for value in -3..=3i64 {
                let cost = r.rules.characteristic_costs[&value.to_string()];
                let refused = (cost > left).then(|| format!("costs {cost}; {left} points left"))
                    .or_else(|| (great > 0 && value < 3).then(|| "Great needs a score of +3 first".into()))
                    .or_else(|| (poor > 0 && value > -3).then(|| "Poor needs a score of -3 first".into()));
                let label = format!("{value:+} ({})", if cost >= 0 { format!("costs {cost}") } else { format!("gives {}", -cost) });
                options.push(opt(&value.to_string(), label, "", refused));
            }
            let title = format!("{} ({left} points left)", c.name);
            let v: i64 = self.take(Self::slot(&format!("char-{}", c.id), "characteristic", title, options))?
                .parse().map_err(|_| Stop::Bad("characteristic".into()))?;
            bought.insert(c.id.clone(), v);
            let raised = (v + great).min(5) - poor;
            let bonus: i64 = self.build.traits.iter().filter_map(|t| r.trait_(&t.id))
                .filter_map(|t| t.characteristic_bonus.get(&c.id)).sum();
            self.build.characteristics.insert(c.id.clone(), (raised.max(-5) + bonus).clamp(-6, 6));
        }
        Ok(())
    }

    fn spend(&mut self, id: &str, title: &str, pool: u32, allowed: &[String], arts_open: bool) -> Result<(), Stop> {
        let r = self.r;
        let kind: &'static str = match id { "childhood" => "childhood", "later-life" => "later-life",
            "apprenticeship" => "apprenticeship", _ => "bonus" };
        let mut left = pool;
        loop {
            let mut options = Vec::new();
            for target in allowed {
                let art = r.art(target).is_some();
                let (have, cost) = if art { (self.build.art(target), art_xp as fn(u32) -> u32) }
                    else { (self.build.ability(target), ability_xp as fn(u32) -> u32) };
                let affinity = self.build.affinity(target);
                let current = self.build.xp.get(target).copied().unwrap_or(0);
                let spend = spend_for(cost(have + 1).saturating_sub(current), affinity);
                let cap = (!art).then(|| ability_cap(r, self.build.age, affinity));
                let refused = cap.filter(|c| have + 1 > *c).map(|c| format!("score capped at {c} at this age"))
                    .or_else(|| (spend > left).then(|| format!("needs {spend} experience")));
                options.push(opt(target, format!("{} {} ({spend} xp)", r.name(target), have + 1), "", refused));
            }
            if (options.iter().all(|o| o.refused.is_some()) || left == 0) && !self.saved_next(id) {
                return Ok(());
            }
            let short: Vec<String> = if arts_open {
                r.rules.magus_minimums.iter().filter(|(a, min)| self.build.ability(a) < **min)
                    .map(|(a, min)| format!("{} {min}", r.name(a))).collect()
            } else { Vec::new() };
            options.push(opt(DONE, "Done", format!("{left} experience unspent is lost."),
                (!short.is_empty()).then(|| format!("a magus needs at least {}", short.join(", ")))));
            let choice = self.take(Self::slot(id, kind, format!("{title} ({left} xp left)"), options))?;
            if choice == DONE {
                return Ok(());
            }
            let current = self.build.xp.get(&choice).copied().unwrap_or(0);
            let art = r.art(&choice).is_some();
            let have = if art { self.build.art(&choice) } else { self.build.ability(&choice) };
            let need = if art { art_xp(have + 1) } else { ability_xp(have + 1) }.saturating_sub(current);
            let affinity = self.build.affinity(&choice);
            let spent = spend_for(need, affinity);
            left = left.saturating_sub(spent);
            *self.build.xp.entry(choice).or_default() += with_affinity(spent, affinity);
        }
    }
}

pub fn walk(r: &Records, draft: &Draft) -> Result<Walked, String> {
    let mut w = Walk { r, choices: &draft.choices, at: 0, build: Build::default(), made: Vec::new() };
    let progress = match w.run() {
        Ok(()) if w.at == draft.choices.len() => Progress::Complete,
        Ok(()) => return Err("the draft holds choices past a finished character".into()),
        Err(Stop::Pending(slot)) => Progress::Pending(slot),
        Err(Stop::Bad(why)) => return Err(why),
    };
    Ok(Walked { build: w.build, made: w.made, progress })
}

pub fn choose(r: &Records, draft: &mut Draft, slot: &str, value: &str) -> Result<Made, String> {
    let Progress::Pending(pending) = walk(r, draft)?.progress else {
        return Err("every choice is already made".into());
    };
    if pending.id != slot {
        return Err(format!("the next decision is {}", pending.title));
    }
    let o = pending.options.iter().find(|o| o.value == value)
        .ok_or_else(|| format!("{value} is not an option for {}", pending.title))?;
    if let Some(why) = &o.refused {
        return Err(format!("{}: {why}", o.label));
    }
    draft.choices.push(Choice { slot: slot.into(), value: value.into() });
    let walked = walk(r, draft)?;
    walked.made.last().cloned().ok_or_else(|| "nothing was recorded".into())
}

pub fn finished(r: &Records, draft: &Draft) -> Result<Build, String> {
    match walk(r, draft)?.progress {
        Progress::Complete => Ok(walk(r, draft)?.build),
        Progress::Pending(slot) => Err(format!("still to choose: {}", slot.title)),
    }
}
