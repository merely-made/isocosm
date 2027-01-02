use super::{Act, Genetics, Haze, Program, Urge, Vitals, compile::{Reader, Ref}, felt::odour};
use crate::{
    directing::{destinations, hunts, moves},
    rules::{Binding, Effect, Process},
    schema::{Entity, Id, Site},
    simulation::Simulation,
};

const STRONGEST: i64 = 6 * 255;
const USUAL: i64 = 2;

#[derive(Clone, Debug, Default)]
pub(crate) struct Urges {
    unit: i64,
    pub(super) eat: i64,
    strike: i64,
    rest: i64,
    flee: i64,
    tend: i64,
    seeks: Vec<(Ref, i64)>,
}

fn rests(p: &Process) -> bool {
    p.effects.iter().chain(&p.commitments).any(|e| matches!(e, Effect::Heal { rest: true, .. }))
}

fn gives(p: &Process) -> bool {
    p.effects
        .iter()
        .chain(&p.commitments)
        .any(|e| matches!(e, Effect::Transfer { from: Binding::Actor, to: Binding::Target, .. }))
}

pub(super) fn scent(v: &Vitals, g: &Genetics, air: &Haze, of: Ref) -> i64 {
    let bound = i64::from(g.bound);
    air.0
        .iter()
        .filter(|d| match of {
            Ref::Kind(k) => d.id.kind() == k,
            Ref::Dose(id) => d.id == id,
            Ref::Level(_) => false,
        })
        .map(|d| i64::from(d.level) * (bound + i64::from(v.worth(g.smell(d.id)))) / bound)
        .max()
        .unwrap_or(0)
}

impl Urges {
    pub(super) fn of(p: &Program, v: &Vitals, unit: i64, pull: u8) -> Self {
        let mut urges = Self { unit, ..Self::default() };
        let mut weights = vec![0i32; p.wires.len()];
        for w in p.wires.iter().filter(|w| w.stage.open(v.late)) {
            weights[usize::from(w.line)] += v.dialled(i32::from(w.weight), w.dial);
        }
        let most = i32::from(pull);
        for (w, weight) in p.wires.iter().zip(weights).filter(|(_, weight)| *weight != 0) {
            let weight = i64::from(weight.clamp(-most, most));
            let level = match w.reader {
                Reader::Level(of) => i64::from(v.read(of)),
                Reader::Lack(of) => 255 - i64::from(v.read(of)),
                Reader::Near => if v.near { 255 } else { 0 },
                Reader::Smell(of) => {
                    if w.to == Urge::Approach {
                        urges.seeks.push((of, weight));
                    }
                    continue;
                },
            };
            let sum = weight * level;
            match w.to {
                Urge::Eat => urges.eat += sum,
                Urge::Strike => urges.strike += sum,
                Urge::Rest | Urge::Hide | Urge::Wait => urges.rest += sum,
                Urge::Flee | Urge::Approach => urges.flee += sum,
                Urge::Tend => urges.tend += sum,
            }
        }
        let acting = |act: Act, by: &mut i64| if v.acting(act) { *by += STRONGEST / 2 };
        acting(Act::Feed, &mut urges.eat);
        acting(Act::Still, &mut urges.rest);
        acting(Act::Dash, &mut urges.flee);
        acting(Act::Tend, &mut urges.tend);
        urges
    }
}

impl Simulation {
    pub(crate) fn urges(&self, actor: Id) -> Option<Urges> {
        let g = self.genesis.rules.genome.as_ref()?;
        let e = self.body_at_start(actor)?;
        let program = self.genome_of(actor, e)?.program(g);
        if program.wires.is_empty() {
            return None;
        }
        let heaviest = crate::meaning::needs(&self.genesis.rules).iter().map(|n| -n.weight.min(0)).max().unwrap_or(0).max(1);
        Some(Urges::of(program, self.vitals_of(actor)?, heaviest * 100 * i64::from(g.sway), g.pull))
    }

    pub(crate) fn urged(&self, actor: Id, p: &Process, urges: &Urges, place: Id, site: Option<&Site>) -> i64 {
        let sum = if hunts(p) {
            urges.eat + urges.strike
        } else if moves(p) {
            urges.flee + self.beckons(actor, p, urges, place, site)
        } else if rests(p) {
            urges.rest
        } else if gives(p) {
            urges.tend
        } else {
            0
        };
        sum * urges.unit / (STRONGEST * USUAL)
    }

    fn beckons(&self, actor: Id, p: &Process, urges: &Urges, place: Id, site: Option<&Site>) -> i64 {
        let (Some(g), Some(v), Some(site)) = (&self.genesis.rules.genome, self.vitals_of(actor), site) else { return 0 };
        if urges.seeks.is_empty() || self.state.haze.is_empty() {
            return 0;
        }
        let here = self.air_at(place);
        let scents = |air: &Haze| urges.seeks.iter().map(|&(of, weight)| weight * scent(v, g, air, of)).sum::<i64>();
        let near = scents(&here);
        destinations(p, site).into_iter().map(|to| scents(&self.air_at(to)) - near).max().unwrap_or(0).max(0)
    }

    pub(crate) fn smell_of(&self, id: Id, e: &Entity) -> Option<u16> {
        let g = self.genesis.rules.genome.as_ref()?;
        Some(odour(self.genome_of(id, e)?.program(g).smell, &e.lineage))
    }

    pub(crate) fn turns_away(&self, actor: Id, target: Option<Id>, process: &Process) -> bool {
        let (Some(g), Some(target)) = (&self.genesis.rules.genome, target) else { return false };
        let (Some(v), Some(prey)) = (self.vitals_of(actor), self.body_at_start(target)) else { return false };
        if v.memories.is_empty() {
            return false;
        }
        let Some(smell) = self.smell_of(target, prey) else { return false };
        let refuses = v.refuses(g, smell, v.levels[g.role(super::Role::Fuel)]);
        refuses > 0
            && crate::draw(self.genesis.dynamics_seed(), &process.id, &[actor, target, self.state.tick]) % 256 < u64::from(refuses)
    }
}
