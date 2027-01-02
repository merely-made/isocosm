use super::{Act, Around, ChemId, Event, Genetics, Into, Program, Role, Vitals, chemical::{LEVELS, SHARED}};
use super::{compile::{Answer, Dial, Ref, Sense, Trigger}, place::Emitted, vitals::put};

const SHUN: i32 = -8;
const SEEK: i32 = 1;
const STOCK: u8 = 20;
const EASED: u8 = 25;
const MARKED: u8 = 6;

pub(super) fn part(level: u8, rate: u8) -> u8 {
    if level == 0 || rate == 0 { 0 } else { ((u32::from(level) * u32::from(rate)).div_ceil(256)) as u8 }
}

#[derive(Debug, Default)]
pub(crate) struct Outcome {
    pub wounds: u32,
    pub shed: u32,
    pub sleeps: bool,
    pub emitted: Emitted,
    pub given: Vec<(Option<ChemId>, u8, u8)>,
}

fn bounded(level: u8, by: i32) -> u8 {
    (i32::from(level) + by).clamp(0, 255) as u8
}

impl Vitals {
    pub(super) fn read(&self, of: Ref) -> u8 {
        match of {
            Ref::Level(i) => self.levels[usize::from(i)],
            Ref::Dose(id) => self.carried.iter().find(|d| d.id == id).map_or(0, |d| d.level),
            Ref::Kind(k) => self.carried.iter().filter(|d| d.id.kind() == k).map(|d| d.level).max().unwrap_or(0),
        }
    }

    pub(super) fn dialled(&self, n: i32, dial: Option<Dial>) -> i32 {
        match dial {
            None => n,
            Some(Dial::Lifted(of)) => n * i32::from(self.read(of)) / 128,
            Some(Dial::Held(of)) => n * (255 - i32::from(self.read(of))) / 255,
        }
    }

    pub(super) fn sets_off(&self, when: Trigger, events: u16, a: &Around) -> bool {
        match when {
            Trigger::Always => true,
            Trigger::On(bit) => events & bit != 0,
            Trigger::Taste(of) => self.read(of) > 0,
            Trigger::Smell(Ref::Dose(id)) => a.air.level(id) > 0,
            Trigger::Smell(Ref::Kind(k)) => a.air.0.iter().any(|d| d.id.kind() == k),
            Trigger::Smell(Ref::Level(_)) => false,
        }
    }

    pub(super) fn fires(&self, answer: &Answer, events: u16) -> bool {
        match answer.sense {
            Sense::Over(of, n) => self.dialled(i32::from(self.read(of)), answer.dial) > i32::from(n),
            Sense::Under(of, n) => i32::from(self.read(of)) < self.dialled(i32::from(n), answer.dial),
            Sense::On(bit) => events & bit != 0 && self.dialled(255, answer.dial) >= 128,
        }
    }

    fn produce(&mut self, p: &Program, g: &Genetics, a: &Around, count: u64, out: &mut Outcome) {
        let events = self.events | a.events;
        let mut left = if p.crowded { vec![g.outlet; p.makes.len()] } else { Vec::new() };
        for m in &p.makes {
            if !m.stage.open(self.late) || (m.daily && !a.dawn) {
                continue;
            }
            let mut amount = m.amount;
            if !self.sets_off(m.when, events, a) {
                continue;
            }
            if let Trigger::Taste(Ref::Kind(k)) = m.when
                && self.carried.iter().any(|d| d.id.kind() == k && self.marks.contains(&d.id))
            {
                amount = amount.saturating_mul(MARKED);
            }
            amount = bounded(0, self.dialled(i32::from(amount), m.dial)).min(g.outlet);
            if let Some(left) = left.get_mut(usize::from(m.outlet)) {
                amount = amount.min(*left);
                *left -= amount;
            }
            if amount == 0 {
                continue;
            }
            if m.costs {
                self.owed = self.owed.saturating_add(u32::from(amount));
            }
            match (m.into, m.what) {
                (Into::Body, Ref::Level(i)) => self.raise(i, amount),
                (Into::Body, Ref::Dose(id)) => put(&mut self.carried, id, amount, g.carried),
                (Into::Gut, Ref::Dose(id)) => self.swallow(g, id, amount),
                (Into::Air, Ref::Dose(id)) => Emitted::add(&mut out.emitted.air, id, u64::from(amount) * count),
                (Into::Ground, Ref::Dose(id)) => Emitted::add(&mut out.emitted.ground, id, u64::from(amount) * count),
                (Into::Host, Ref::Dose(id)) => out.given.push((Some(id), 0, amount)),
                (Into::Host, Ref::Level(i)) => out.given.push((None, i, amount)),
                _ => {},
            }
        }
    }

    fn react(&mut self, p: &Program, g: &Genetics) {
        let open = (self.levels, self.gut.clone(), self.carried.clone());
        let late = self.late;
        let rates: Vec<u8> = p.mixes.iter().map(|m| bounded(0, self.dialled(i32::from(m.rate), m.dial))).collect();
        for (m, rate) in p.mixes.iter().zip(rates).filter(|(m, _)| m.stage.open(late)) {
            let doses = if m.gut { &open.1 } else { &open.2 };
            let opening = |of: Ref| match of {
                Ref::Level(i) => open.0[usize::from(i)],
                Ref::Dose(id) => doses.iter().find(|d| d.id == id).map_or(0, |d| d.level),
                Ref::Kind(_) => 0,
            };
            let [Some(a), b] = m.take else { continue };
            let (a, b) = match (a, b) {
                (Ref::Kind(_), Some(b)) => (b, Some(a)),
                _ => (a, b),
            };
            let each: Vec<Ref> = match (a, b) {
                (Ref::Kind(k), None) | (_, Some(Ref::Kind(k))) => doses.iter().filter(|d| d.id.kind() == k).map(|d| Ref::Dose(d.id)).collect(),
                (_, Some(b)) => vec![b],
                (a, None) => vec![a],
            };
            for other in each {
                let least = if b.is_some() { opening(a).min(opening(other)) } else { opening(other) };
                let used = part(least, rate);
                if used == 0 {
                    continue;
                }
                if b.is_some() && m.give != Some(a) {
                    self.less(a, used, m.gut);
                }
                self.less(other, used, m.gut);
                match m.give {
                    Some(give) if give == a => {},
                    Some(Ref::Level(i)) => self.raise(i, used),
                    Some(Ref::Dose(id)) if m.gut => self.swallow(g, id, used),
                    Some(Ref::Dose(id)) => put(&mut self.carried, id, used, g.carried),
                    _ => {},
                }
            }
        }
    }

    fn less(&mut self, of: Ref, by: u8, gut: bool) {
        match of {
            Ref::Level(i) => self.levels[usize::from(i)] = self.levels[usize::from(i)].saturating_sub(by),
            Ref::Dose(id) => {
                let doses = if gut { &mut self.gut } else { &mut self.carried };
                if let Some(d) = doses.iter_mut().find(|d| d.id == id) {
                    d.level = d.level.saturating_sub(by);
                }
            },
            Ref::Kind(_) => {},
        }
    }

    fn world(&mut self, p: &Program, g: &Genetics, a: &Around, rooted: bool) {
        for (level, shared) in self.levels.iter_mut().zip(&g.shared) {
            *level -= part(*level, shared.fade);
        }
        let push = |levels: &mut [u8; LEVELS], id: ChemId, used: u8| {
            let kind = g.kind_of(id);
            if let (Some(onto), true) = (g.onto(kind), used > 0) {
                let by = i32::from(used) * i32::from(kind.gain) * g.potency(id) / 128;
                levels[onto] = bounded(levels[onto], by);
            }
        };
        for d in &mut self.carried {
            let used = part(d.level, g.kind_of(d.id).clear);
            d.level -= used;
            push(&mut self.levels, d.id, used);
        }
        for (i, id) in p.slots.iter().enumerate() {
            let level = &mut self.levels[SHARED + i];
            *level -= part(*level, g.kind_of(*id).clear);
        }
        for i in 0..self.gut.len() {
            let d = self.gut[i];
            let kind = g.kind_of(d.id);
            let passed = part(d.level, kind.pass);
            self.gut[i].level -= passed;
            if kind.absorbs {
                self.absorb(g, p, d.id, passed);
            } else {
                push(&mut self.levels, d.id, passed);
            }
        }
        if rooted {
            for d in &a.ground.0 {
                self.absorb(g, p, d.id, part(d.level, g.kind_of(d.id).taken));
            }
        }
        self.gut.retain(|d| d.level > 0);
        self.carried.retain(|d| d.level > 0);
    }

    fn respond(&mut self, p: &Program, g: &Genetics, a: &Around, was: u8, out: &mut Outcome) {
        let (fuel, hurt, growth) = (g.role(Role::Fuel), g.role(Role::Hurt), g.role(Role::Growth));
        let mut events = self.events | a.events;
        if was >= EASED && self.levels[hurt] < EASED {
            events |= Event::Relieved.bit();
        }
        let (mut acts, late) = (0u16, self.late);
        for answer in p.answers.iter().filter(|r| r.stage.open(late)) {
            if !self.fires(answer, events) {
                continue;
            }
            let cause = match answer.sense {
                Sense::Over(of, _) | Sense::Under(of, _) => Some(of),
                Sense::On(_) => None,
            };
            let rises = self.acts & answer.act.bit() == 0 && acts & answer.act.bit() == 0;
            acts |= answer.act.bit();
            match answer.act {
                Act::Wound => out.wounds += 1,
                Act::Shun => self.credit(g, SHUN),
                Act::Seek => self.credit(g, SEEK),
                Act::Mark => {
                    for d in &self.carried {
                        let harmful = matches!(cause, Some(Ref::Kind(k)) if d.id.kind() == k);
                        if harmful && !self.marks.contains(&d.id) {
                            self.marks.push(d.id);
                        }
                    }
                    if self.marks.len() > usize::from(g.memories) {
                        self.marks.remove(0);
                    }
                },
                Act::Stock => {
                    if self.levels[fuel] > 0 && self.levels[growth] < u8::MAX {
                        self.levels[growth] = self.levels[growth].saturating_add(STOCK);
                        self.owed = self.owed.saturating_add(u32::from(STOCK));
                    }
                },
                Act::Shed if rises => out.shed += 1,
                Act::Sleep if rises => {
                    out.sleeps = true;
                    if let Some(Ref::Level(i)) = cause {
                        self.levels[usize::from(i)] = 0;
                    }
                },
                Act::Turn => {
                    self.late = !self.late;
                    if let Some(Ref::Level(i)) = cause {
                        self.levels[usize::from(i)] = 0;
                    }
                },
                _ => {},
            }
        }
        self.acts = acts;
    }
}

pub(crate) struct Body<'a> {
    pub program: &'a Program,
    pub fuel: u8,
    pub rooted: bool,
    pub count: u64,
}

pub(crate) fn step(v: &mut Vitals, b: &Body<'_>, g: &Genetics, a: &Around, out: &mut Outcome) {
    let (p, hurt) = (b.program, g.role(Role::Hurt));
    if b.fuel > v.levels[g.role(Role::Fuel)] {
        v.feel(Event::Fed);
    }
    a.read(&mut v.levels, g, b.fuel);
    if v.levels[g.role(Role::Growth)] >= p.ripe {
        v.feel(Event::Ripe);
    }
    if a.dawn {
        v.owed = v.owed.saturating_add(p.upkeep);
    }
    let was = v.levels[hurt];
    v.produce(p, g, a, b.count, out);
    if !p.mixes.is_empty() {
        v.react(p, g);
    }
    v.world(p, g, a, b.rooted);
    v.respond(p, g, a, was, out);
    v.fade_tastes();
    v.near = a.moving;
    v.events = 0;
}

impl Vitals {
    pub(crate) fn due(&mut self, g: &Genetics) -> u64 {
        let whole = self.owed / g.unit;
        self.owed %= g.unit;
        u64::from(whole)
    }
}
