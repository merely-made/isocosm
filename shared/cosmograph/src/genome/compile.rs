use super::{Act, At, Cause, Chem, ChemId, Cue, Dose, Gene, Genetics, Genome, Into, Role, Stage, Urge, When, chemical::SHARED};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ref {
    Level(u8),
    Dose(ChemId),
    Kind(u8),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Trigger {
    Always,
    On(u16),
    Taste(Ref),
    Smell(Ref),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Make {
    pub when: Trigger,
    pub what: Ref,
    pub into: Into,
    pub amount: u8,
    pub costs: bool,
    pub daily: bool,
    pub stage: Stage,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Mix {
    pub take: [Option<Ref>; 2],
    pub give: Option<Ref>,
    pub rate: u8,
    pub gut: bool,
    pub stage: Stage,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Sense {
    Over(Ref, u8),
    Under(Ref, u8),
    On(u16),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Answer {
    pub sense: Sense,
    pub act: Act,
    pub stage: Stage,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Reader {
    Level(Ref),
    Lack(Ref),
    Smell(Ref),
    Near,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Wired {
    pub reader: Reader,
    pub to: Urge,
    pub weight: i8,
    pub stage: Stage,
}

#[derive(Debug, Default)]
pub(crate) struct Program {
    pub(super) makes: Vec<Make>,
    pub(super) mixes: Vec<Mix>,
    pub(super) answers: Vec<Answer>,
    pub(super) wires: Vec<Wired>,
    pub(crate) flesh: Vec<Dose>,
    pub(crate) skin: Vec<Dose>,
    pub(crate) bite: Vec<Dose>,
    pub(crate) proof: Vec<ChemId>,
    pub(super) slots: Vec<ChemId>,
    pub(crate) smell: u16,
    pub(super) acts: u16,
    pub(super) upkeep: u32,
    pub(crate) ripe: u8,
}

impl Stage {
    pub(super) fn open(self, late: bool) -> bool {
        match self {
            Self::Always => true,
            Self::Early => !late,
            Self::Late => late,
        }
    }
}

fn top(all: &mut Vec<Dose>, id: ChemId, level: u8) {
    match all.iter_mut().find(|d| d.id == id) {
        Some(d) => d.level = d.level.max(level),
        None => all.push(Dose { id, level }),
    }
}

impl Program {
    pub(super) fn of(genome: &Genome, g: &Genetics) -> Self {
        let slots = genome.slots();
        let id = |chem: Chem| match chem {
            Chem::Own(i) => genome.drawn.get(usize::from(i)).map(|n| n.id),
            Chem::World(i) => g.world.get(usize::from(i)).and_then(|w| g.world_id(&w.name)),
            _ => None,
        };
        let body = |chem: Chem| match chem {
            Chem::Shared(i) => Ref::Level(i),
            Chem::Any(k) => Ref::Kind(k),
            Chem::Own(i) => match slots.get(usize::from(i)).copied().flatten() {
                Some(slot) => Ref::Level(slot),
                None => Ref::Dose(id(chem).unwrap_or(ChemId(0))),
            },
            Chem::World(_) => Ref::Dose(id(chem).unwrap_or(ChemId(0))),
        };
        let loose = |chem: Chem| match chem {
            Chem::Shared(i) => Ref::Level(i),
            Chem::Any(k) => Ref::Kind(k),
            _ => Ref::Dose(id(chem).unwrap_or(ChemId(0))),
        };
        let mut p = Self { ripe: u8::MAX, ..Self::default() };
        let mut held: Vec<(u8, ChemId)> = slots
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| Some(((*slot)?, genome.drawn[i].id)))
            .collect();
        held.sort_by_key(|(slot, _)| *slot);
        p.slots = held.into_iter().map(|(_, id)| id).collect();
        let mut splits = Vec::new();
        for row in &genome.rows {
            let stage = row.stage;
            match row.gene {
                Gene::Produce { what, when, into, amount, costs, daily } => {
                    let shelf = match into {
                        Into::Flesh => Some(&mut p.flesh),
                        Into::Skin if matches!(when, When::Always | When::On(super::Event::Touched | super::Event::Light)) => Some(&mut p.skin),
                        Into::Bite => Some(&mut p.bite),
                        _ => None,
                    };
                    if let (Some(shelf), Some(id)) = (shelf, id(what)) {
                        top(shelf, id, amount);
                        if into != Into::Bite {
                            p.upkeep += u32::from(amount);
                        }
                        continue;
                    }
                    if into == Into::Ground && let Some(id) = id(what) && !p.proof.contains(&id) {
                        p.proof.push(id);
                    }
                    if into == Into::Air && let Some(id) = id(what) {
                        p.smell |= g.smell(id);
                    }
                    let when = match when {
                        When::Always => Trigger::Always,
                        When::On(event) => Trigger::On(event.bit()),
                        When::Taste(c) => Trigger::Taste(body(c)),
                        When::Smell(c) => Trigger::Smell(loose(c)),
                    };
                    let what = if into == Into::Body { body(what) } else { loose(what) };
                    p.makes.push(Make { when, what, into, amount, costs, daily, stage });
                },
                Gene::React { take, give, rate, at: At::Bitten } => splits.push((take, give, rate)),
                Gene::React { take, give, rate, at } => {
                    let to = |c: Chem| if at == At::Gut { loose(c) } else { body(c) };
                    p.mixes.push(Mix { take: take.map(|c| c.map(to)), give: give.map(to), rate, gut: at == At::Gut, stage });
                },
                Gene::Respond { cause, act } => {
                    let sense = match cause {
                        Cause::Over(c, n) => Sense::Over(body(c), n),
                        Cause::Under(c, n) => Sense::Under(body(c), n),
                        Cause::On(event) => Sense::On(event.bit()),
                    };
                    if let (Act::Breed, Sense::Over(Ref::Level(level), n)) = (act, sense)
                        && usize::from(level) == g.role(Role::Growth)
                    {
                        p.ripe = p.ripe.min(n);
                    }
                    p.acts |= act.bit();
                    p.answers.push(Answer { sense, act, stage });
                },
                Gene::Wire { from, to, weight } => {
                    let reader = match from {
                        Cue::Level(c) => Reader::Level(body(c)),
                        Cue::Lack(c) => Reader::Lack(body(c)),
                        Cue::Smell(c) => Reader::Smell(loose(c)),
                        Cue::Near => Reader::Near,
                    };
                    p.wires.push(Wired { reader, to, weight, stage });
                },
            }
        }
        for (take, give, rate) in splits {
            let ids = take.map(|c| c.and_then(id));
            let level = |id: Option<ChemId>| match id {
                Some(id) => p.flesh.iter().find(|d| d.id == id).map_or(0, |d| d.level),
                None => 0,
            };
            let least = if take[1].is_some() { level(ids[0]).min(level(ids[1])) } else { level(ids[0]) };
            let made = super::step::part(least, rate);
            for d in p.flesh.iter_mut().filter(|d| ids.contains(&Some(d.id))) {
                d.level -= made;
            }
            if let Some(id) = give.and_then(id) {
                top(&mut p.flesh, id, made);
            }
        }
        for shelf in [&mut p.flesh, &mut p.skin, &mut p.bite] {
            shelf.retain(|d| d.level > 0);
            shelf.sort();
            for d in shelf.iter() {
                if !p.proof.contains(&d.id) {
                    p.proof.push(d.id);
                }
            }
        }
        for d in p.flesh.iter().chain(&p.skin) {
            p.smell |= g.smell(d.id);
        }
        p
    }

    pub(super) fn slot(&self, id: ChemId) -> Option<usize> {
        self.slots.iter().position(|s| *s == id).map(|i| i + SHARED)
    }

    pub(crate) fn has(&self, act: Act) -> bool {
        self.acts & act.bit() != 0
    }
}
