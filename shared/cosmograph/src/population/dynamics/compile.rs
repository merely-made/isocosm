use super::{day::Way, *};
use crate::{meaning::value, process::IntakePort, schema::PartId};
use std::collections::btree_map::Entry;
mod audit;
mod canopy;
mod traits;
pub(super) use canopy::Canopy;

const PER_LINEAGE: [&str; 15] = [
    "ecology:upkeep-", "ecology:death-", "ecology:age-", "ecology:hazard-", "ecology:birth-",
    "ecology:produce-", "ecology:feed-", "ecology:dormant-upkeep-", "ecology:dormant-death-",
    "ecology:wake-", "ecology:rot-", "guard:rent-", "detritus:eat-", "nutrients:tuned-", "mutualism:exchange-",
];

/// What a body's canopy and the laying of its tissue read: its line, traits, document and parts.
/// Where it stands and what it remembers are no part of it, so a body that crosses keeps its curve.
pub(super) type Laid = (Key, BTreeSet<Key>, Option<crate::schema::BodyDocument>, BTreeMap<PartId, Arc<crate::schema::Part>>);

type PartKey = (Option<IntakePort>, Vec<(Key, u32)>, Vec<Key>, Vec<Key>, Vec<Key>, bool);

/// What a body's daily rates depend on, apart from how much it holds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct FormKey {
    lineage: Key,
    traits: Vec<Key>,
    parts: Vec<PartKey>,
    plate: Option<PartId>,
}

fn form_key(rules: &Rules, e: &Entity) -> FormKey {
    let dormant = rules.dormancy.as_ref().map(|d| &d.key);
    FormKey {
        lineage: e.lineage.clone(),
        traits: e.traits.iter().filter(|t| Some(*t) != dormant).cloned().collect(),
        parts: e
            .living()
            .map(|(id, p)| {
                (
                    p.port,
                    p.cells.iter().map(|(k, v)| (k.clone(), *v)).collect(),
                    p.functions.iter().cloned().collect(),
                    p.traits.iter().cloned().collect(),
                    p.matter.keys().cloned().collect(),
                    ecology::tough(e, id),
                )
            })
            .collect(),
        plate: crate::trophic::fixing_plate(e),
    }
}

pub(super) fn tissue(e: &Entity) -> Option<Key> {
    traits::index(e).ok().map(|i| format!("matter:{i}-0"))
}

/// The body apart from what it holds and when it was born.
fn bare(e: &Entity) -> Arc<Entity> {
    let mut bare = e.clone();
    bare.accounts.clear();
    bare.born = 0;
    bare.body_revision = 0;
    for part in bare.parts.values_mut().filter(|p| !p.matter.is_empty() || p.nourishment.is_some()) {
        let part = Arc::make_mut(part);
        part.matter.values_mut().for_each(|held| *held = 0);
        part.nourishment = None;
    }
    Arc::new(bare)
}

pub(super) fn ground(site: &Site) -> Ground {
    Ground {
        soil: std::array::from_fn(|i| value(&site.accounts, &ecology::axis(i as u32))),
        owed: std::array::from_fn(|i| {
            site.conditions.get(&format!("nutrients:owed-{i}")).copied().unwrap_or(0).max(0) as u64
        }),
        light: value(&site.accounts, "sim:energy"),
        dung: value(&site.accounts, ecology::DUNG),
    }
}

fn period(p: &Process) -> Tick {
    p.period.unwrap_or(1).max(1)
}

fn clock(p: &Process) -> Option<Vec<(Key, i64, Tick)>> {
    let plain = p.causation == crate::rules::Causation::Agentless
        && p.requires.is_empty()
        && p.commitments.is_empty()
        && p.risk.is_none()
        && p.target.is_none()
        && !p.effects.is_empty();
    if !plain {
        return None;
    }
    p.effects
        .iter()
        .map(|e| match e {
            Effect::Condition { key, delta } => Some((key.clone(), *delta, period(p))),
            _ => None,
        })
        .collect()
}

fn travels(p: &Process) -> bool {
    p.causation == crate::rules::Causation::Choice
        && p.commitments.is_empty()
        && p.risk.is_none()
        && !p.effects.is_empty()
        && p.effects.iter().all(Effect::travels)
}

/// One of the rules' moves: the choice's name, the step it takes, the named place it starts
/// from, and the ticks of a member's age between its turns where its route does not say.
#[derive(Clone, Debug)]
pub(super) struct Move {
    name: Key,
    step: Effect,
    origin: Option<Key>,
    every: Option<Tick>,
}

impl Move {
    fn of(id: &Key, p: &Process) -> Self {
        let origin = p.requires.iter().find_map(|q| match q {
            Query::Condition { key, .. } if key.starts_with("site:") => Some(key.clone()),
            _ => None,
        });
        // A crossing by a side comes due by its route's travel time, any other move by its own period.
        let crossing = p.period == Some(1) && matches!(p.effects.as_slice(), [Effect::Cross { .. }]);
        Self { name: id.clone(), step: p.effects[0].clone(), origin, every: (!crossing).then(|| p.period.unwrap_or(1)) }
    }

    /// The way this move opens out of a place, as the scheduler reads it there.
    pub(super) fn way(&self, site: &Site) -> Option<Way> {
        if self.origin.as_ref().is_some_and(|key| site.conditions.get(key).copied().unwrap_or(0) < 1) {
            return None;
        }
        let (to, via) = self.step.passage(site)?;
        let route = crate::journey::route(site, to, via)?;
        Some(Way { name: self.name.clone(), to, every: self.every.unwrap_or(route.travel) })
    }
}

pub(super) fn plan(g: &Genesis) -> std::result::Result<Plan, String> {
    let r = &g.rules;
    let unmapped = [
        (r.cohort_births, "counted births"),
        (r.continuity.is_some(), "biological continuity"),
        (r.spread_capacity.is_some(), "capacity-bound spreads"),
        (r.item_custody.is_some(), "item custody"),
        (r.local_reserve, "local reserves"),
        (!r.root_stores.is_empty(), "root stores"),
        (r.climate.is_some(), "climate"),
    ];
    if let Some((_, what)) = unmapped.iter().find(|(on, _)| *on) {
        return Err(format!("{what} have no daily form"));
    }
    let sun = r.processes.get("ecology:sunlight").ok_or("the world has no ecological sunlight")?;
    let sunlight = sun
        .effects
        .iter()
        .find_map(|e| match e {
            Effect::Sunlight { full, .. } => Some(*full),
            _ => None,
        })
        .ok_or("sunlight has no credit")?;
    let light_limit = sun
        .requires
        .iter()
        .find_map(|q| match q {
            Query::Below { who: Binding::Place, amount, .. } => Some(*amount),
            _ => None,
        })
        .unwrap_or(u64::MAX);
    let mut plan = Plan {
        sunlight,
        sun_every: period(sun),
        light_limit,
        clocks: Vec::new(),
        dung_rot: None,
        rot: crate::ecology::Rot::default().rate,
        sorts: Vec::new(),
        forms: Vec::new(),
        samples: Vec::new(),
        index: BTreeMap::new(),
        links: BTreeMap::new(),
        partners: BTreeMap::new(),
        motive: None,
        moves: Vec::new(),
        canopies: BTreeMap::new(),
    };
    let mut rates = BTreeSet::new();
    for (id, p) in r.processes.iter().filter(|(_, p)| p.period.is_some()) {
        shape(id, p, &mut rates)?;
        if travels(p) {
            plan.motive = Some(traits::motive(p, plan.motive)?);
            plan.moves.push(Move::of(id, p));
            continue;
        }
        if id == "ecology:sunlight" || PER_LINEAGE.iter().any(|prefix| id.starts_with(prefix)) {
            continue;
        }
        if id.starts_with("mutualism:assimilate-") {
            continue;
        }
        if id == "detritus:rot" {
            let rule = r.detritus.as_ref().ok_or("dung rots without a detritus rule")?;
            plan.dung_rot = Some((period(p), rule.rot));
        } else if let Some(rest) = id.strip_prefix("nutrients:sort-") {
            let mut parts = rest.split('-').map(str::parse::<u64>);
            match (parts.next(), parts.next()) {
                (Some(Ok(a)), Some(Ok(chunk))) if (1..4).contains(&a) => {
                    plan.sorts.push((a as usize, chunk, period(p)));
                },
                _ => return Err(format!("{id} has no daily form")),
            }
        } else if let Some(clocks) = clock(p) {
            plan.clocks.extend(clocks);
        } else {
            return Err(format!("{id} has no daily form"));
        }
    }
    match (rates.len(), rates.first()) {
        (0, _) => {},
        (1, Some(rate)) => plan.rot = *rate,
        _ => return Err("bodies rot at more than one rate".into()),
    }
    plan.sorts.sort_by_key(|(a, chunk, _)| (*a, std::cmp::Reverse(*chunk)));
    Ok(plan)
}

impl Plan {
    /// Drops the forms read so far; they are read again as bodies are met.
    pub(super) fn forget(&mut self) {
        self.forms.clear();
        self.samples.clear();
        self.index.clear();
        self.links.clear();
        self.partners.clear();
    }

    /// The cohort's form, life and holdings, read once per body.
    pub(super) fn see(
        &mut self,
        seen: &mut HashMap<usize, Seen>,
        rules: &Rules,
        lineages: &BTreeMap<Key, Lineage>,
        group: &Cohort,
    ) -> Result<Option<Seen>> {
        let e = &group.entity;
        let at = Arc::as_ptr(e) as usize;
        if let Some(s) = seen.get(&at)
            && std::ptr::eq(s.body.as_ptr(), Arc::as_ptr(e))
            && s.body.strong_count() > 0
        {
            return Ok(Some(s.clone()));
        }
        // The ground is the place itself, and a particular life lives by the minute: neither is a row.
        let particular = crate::directing::is_participant(e) || (e.alive && (e.authored.is_some() || e.method == Method::Normative));
        if e.kingdom == "kingdom:world" || particular {
            return Ok(None);
        }
        let Some(tissue) = tissue(e) else { return Err(format!("{} has no daily form", e.lineage)) };
        let key = form_key(rules, e);
        let form = match self.index.get(&key) {
            Some(form) => *form,
            None => {
                let mut sample = (**e).clone();
                sample.alive = true;
                if let Some(d) = &rules.dormancy {
                    sample.traits.remove(&d.key);
                }
                let biology = traits::biology(rules, lineages, &sample)?;
                self.forms.push(biology);
                self.samples.push(Arc::new(sample));
                self.index.insert(key, self.forms.len() - 1);
                self.forms.len() - 1
            },
        };
        let held = anatomy::held(e, rules, &tissue);
        let room = if anatomy::anatomical(e, rules, &tissue) { anatomy::room(e, rules, &tissue) } else { u64::MAX };
        let life = match (e.alive, rules.dormant(e)) {
            (false, _) => Life::Dead,
            (true, true) => Life::Dormant,
            (true, false) => Life::Active,
        };
        // A bite takes one part, drawn by what the parts hold; a body without parts is bitten whole.
        let bite = match anatomy::bite_spread(e, rules) {
            None => [1, 1],
            Some((squares, sum)) => {
                let whole = |n: u128| u64::try_from(n).unwrap_or(u64::MAX);
                [whole(squares), whole(sum.saturating_mul(u128::from(held))).max(1)]
            },
        };
        let bare = bare(e);
        let reads = self.forms[form].production.canopy.or(self.forms[form].trade.canopy);
        let lit = match reads.filter(|_| life != Life::Dead && anatomy::anatomical(e, rules, &tissue)) {
            None => None,
            Some((projected, budget)) => {
                if self.canopies.len() > 1 << 14 {
                    self.canopies.clear();
                }
                let laid = (e.lineage.clone(), e.traits.clone(), e.body.clone(), e.parts.clone());
                match self.canopies.entry(laid) {
                    Entry::Occupied(curve) => Some(Arc::clone(curve.get())),
                    Entry::Vacant(slot) => Canopy::of(e, &tissue, projected, budget, held, room).map(|curve| Arc::clone(slot.insert(curve))),
                }
            },
        };
        let mood = if life == Life::Active { traits::mood(rules, lineages, e, &tissue, held) } else { Mood::default() };
        let s = Seen { body: Arc::downgrade(e), form, life, held, room, bite, lit, mood, bare };
        if seen.len() > 1 << 16 {
            seen.retain(|_, s| s.body.strong_count() > 0);
        }
        seen.insert(at, s.clone());
        Ok(Some(s))
    }

    /// Feeding weights and partnerships among the forms met at one place.
    pub(super) fn relate(&mut self, rules: &Rules, lineages: &BTreeMap<Key, Lineage>, forms: &[usize]) -> Result<()> {
        for &a in forms {
            for &b in forms {
                if self.forms[a].meal > 0 && !self.links.contains_key(&(a, b)) {
                    let weights = traits::links(rules, lineages, &self.samples[a], &self.samples[b])?;
                    self.links.insert((a, b), weights);
                }
                if self.forms[a].exchange > 0 && a != b && !self.partners.contains_key(&(a, b)) {
                    let pair = ecology::bargain(rules, &self.samples[a], &self.samples[b]).is_some();
                    self.partners.insert((a, b), pair);
                }
            }
        }
        Ok(())
    }
}

/// Refuses the per-kind processes whose effects the day cannot count.
fn shape(id: &str, p: &Process, rates: &mut BTreeSet<[u64; 2]>) -> std::result::Result<(), String> {
    use crate::rules::{Amount, Expr};
    let no = || Err(format!("{id} has no daily form"));
    if id.starts_with("ecology:birth-") {
        let counted = p.risk.is_none()
            && p.effects.iter().any(|e| matches!(e, Effect::Birth { provision, scatter: None } if provision.len() == 1));
        if !counted {
            return no();
        }
    } else if id.starts_with("ecology:feed-") {
        let bites = matches!(p.effects.first(), Some(Effect::Eat { whole: false, amount: Amount::Fixed(_), .. }));
        if !bites || !p.target.as_ref().is_some_and(|t| t.same_place) {
            return no();
        }
    } else if id.starts_with("ecology:rot-") {
        let rate = p.effects.iter().find_map(|e| match e {
            Effect::Rot { amount: Amount::Computed(Expr::Max(of)), .. } => match of.as_slice() {
                [Expr::Const(1), Expr::Div(top, under)] => match (&**top, &**under) {
                    (Expr::Mul(parts), Expr::Const(d)) => match parts.as_slice() {
                        [Expr::Read(_), Expr::Const(n)] if *n > 0 && *d > 0 => Some([*n as u64, *d as u64]),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        });
        match rate {
            Some(rate) => drop(rates.insert(rate)),
            None => return no(),
        }
    } else if id.starts_with("ecology:produce-") || id.starts_with("mutualism:exchange-") {
        let known = p.effects.iter().all(|e| match e {
            Effect::Transfer { from: Binding::Place, to: Binding::Actor, account, .. } => {
                account == "sim:energy" || (0..4).any(|a| *account == ecology::axis(a))
            },
            _ => true,
        });
        if !known {
            return no();
        }
    }
    Ok(())
}
