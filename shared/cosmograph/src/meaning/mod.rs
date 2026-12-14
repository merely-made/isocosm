// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What each query reads and what each effect does, written once (ruling
//! 219). The individual runner applies them to one member at a time; the
//! crowd applies them to every member of one state at once. Both call this
//! code, so the two can only differ in who is chosen, never in meaning.

use crate::{
    Result,
    anatomy::Half,
    rules::{
        AccountKind, Binding, BodyRules, Conversion, Development, Effect, Need, Query, Reading,
        Rules, Seeding, expressing,
    },
    schema::*,
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) mod births;
pub(crate) mod carriage;
mod effects;
pub(crate) use effects::{convert, effect, shift, spend};
mod grow;
pub(crate) use grow::grow;
mod heal;
pub(crate) use heal::{REST_LEAVES, heal, price};

/// The needs a world's minds read their mood from; none without a mind.
pub(crate) fn needs(rules: &Rules) -> &[Need] {
    rules.mind.as_ref().map_or(&[], |m| &m.needs)
}

pub(crate) fn value(ledger: &Ledger, key: &str) -> u64 {
    ledger.get(key).copied().unwrap_or(0)
}

/// X2's native readings of a body (ruling 453): each the sum, over its
/// living parts, of what one part shows.
pub(crate) fn body_reading(
    body: &Entity,
    r: &Reading,
    rules: &Rules,
    lineages: Option<&BTreeMap<Key, Lineage>>,
) -> i64 {
    let d = || lineages.and_then(|l| l.get(&body.lineage)?.development.as_ref());
    let heals = lineages
        .and_then(|l| l.get(&body.lineage))
        .is_some_and(|l| l.traits.contains(crate::harm::HEAL));
    match r {
        Reading::Lacking { .. } => {
            let lacking = d().map_or(0, |d| crate::growth::lacking_mass(rules, d, body));
            return i64::try_from(lacking).unwrap_or(i64::MAX);
        },
        // Read outside an act, a carriage knows no bite and a room no bound.
        Reading::Carried { .. } => return carried(body, r, rules, d(), heals, None),
        // What resting the next lost cell would cost, where it can be paid.
        Reading::Healing { rest: true, .. } => {
            let own = crate::anatomy::own(rules, &body.lineage);
            let funds = own
                .reserve
                .iter()
                .chain(&own.tissue)
                .map(|k| crate::anatomy::held(body, rules, k))
                .fold(0, u64::saturating_add);
            let cost = crate::harm::healing::next(body)
                .map(|(id, _)| price(body.extent(id), rules, true, heals))
                .filter(|cost| *cost + REST_LEAVES <= funds);
            return i64::try_from(cost.unwrap_or(0)).unwrap_or(i64::MAX);
        },
        Reading::Healing { .. } => {
            let own = crate::anatomy::own(rules, &body.lineage);
            let lands: Vec<_> = own
                .tissue
                .into_iter()
                .chain(own.reserve)
                .chain(own.provision)
                .collect();
            let room = if heals {
                crate::harm::healing::asks(body, rules, &lands)
                    .values()
                    .sum()
            } else {
                0
            };
            return i64::try_from(room).unwrap_or(i64::MAX);
        },
        Reading::Room { key, .. } => {
            let room = crate::anatomy::room(body, rules, key);
            return i64::try_from(room).unwrap_or(i64::MAX);
        },
        _ => {},
    }
    let living = body.living();
    let total: u128 = living
        .map(|(id, p)| r.of_part(body.extent(id), p, rules.body()))
        .sum();
    i64::try_from(total).unwrap_or(i64::MAX)
}

/// What a body's systems carry, as `Reading::Carried` asks it, the part
/// the act's bite landed on being `bitten`; nought where the carriage
/// fails.
pub(crate) fn carried(
    body: &Entity,
    r: &Reading,
    rules: &Rules,
    d: Option<&Development>,
    heals: bool,
    bitten: Option<PartId>,
) -> i64 {
    let Reading::Carried {
        function,
        role,
        ask,
        lands,
        joined,
        ..
    } = r
    else {
        return 0;
    };
    let route = (function.as_str(), *role);
    let joined = joined.as_ref().map(|(f, role)| (f.as_str(), *role));
    let total = carriage::carried(body, rules, d, heals, route, (*ask, lands), bitten, joined);
    i64::try_from(total.unwrap_or(0)).unwrap_or(i64::MAX)
}

/// Whether the rules declare `key` matter, of whatever lineage.
pub(crate) fn matter(rules: &Rules, key: &str) -> bool {
    matches!(rules.accounts.get(key), Some(AccountKind::Matter { .. }))
}

/// The matter a ledger holds: its entries in accounts the rules declare
/// matter, whatever lineage they belong to.
pub(crate) fn mass(ledger: &Ledger, rules: &Rules) -> u128 {
    ledger
        .iter()
        .filter(|(k, _)| matter(rules, k))
        .map(|(_, v)| u128::from(*v))
        .sum()
}

pub(crate) fn debit(ledger: &mut Ledger, key: &str, amount: u64) -> Result<()> {
    let slot = ledger.entry(key.into()).or_default();
    *slot = slot
        .checked_sub(amount)
        .ok_or_else(|| format!("insufficient {key}"))?;
    Ok(())
}

pub(crate) fn credit(ledger: &mut Ledger, key: &str, amount: u64) -> Result<()> {
    let slot = ledger.entry(key.into()).or_default();
    *slot = slot
        .checked_add(amount)
        .ok_or_else(|| format!("account overflow: {key}"))?;
    Ok(())
}

/// A binding to the target, which a process may leave unnamed, or name and
/// then find missing.
pub(crate) enum Named<'a> {
    Unnamed,
    Missing,
    Found(&'a Entity),
}

/// What a query can see. Relations are answered by whoever keeps them.
pub(crate) struct Scene<'a> {
    pub actor: Option<&'a Entity>,
    pub target: Named<'a>,
    /// The actor's part the process binds, if it binds one.
    pub part: Option<PartId>,
    pub site: Option<&'a Site>,
    pub tick: Tick,
    pub related: &'a dyn Fn(&Key) -> Result<bool>,
    pub rules: &'a Rules,
    /// The lineages a body's recipe is read from, where the runner keeps
    /// them.
    pub lineages: Option<&'a BTreeMap<Key, Lineage>>,
}

impl<'a> Scene<'a> {
    fn body(&self, b: Binding) -> Result<&'a Entity> {
        match b {
            Binding::Actor => self.actor.ok_or_else(|| "body missing".into()),
            Binding::Target => match self.target {
                Named::Unnamed => Err("target is required".into()),
                Named::Missing => Err("body missing".into()),
                Named::Found(e) => Ok(e),
            },
            Binding::Place => Err("place is not a body".into()),
            Binding::Part => Err("a part is not a body".into()),
        }
    }
    /// The bound part, as the actor holds it.
    fn part(&self) -> Result<&'a Part> {
        let id = self.part.ok_or("no part is bound")?;
        let actor = self.body(Binding::Actor)?;
        Ok(actor.parts.get(&id).ok_or("bound part missing")?)
    }
    /// The bound part's half-extents, its geometry the document's (674).
    fn half(&self) -> Result<crate::anatomy::Half> {
        let id = self.part.ok_or("no part is bound")?;
        Ok(self.body(Binding::Actor)?.extent(id))
    }
    /// Whether the bound part lives.
    fn part_lives(&self) -> Result<bool> {
        let id = self.part.ok_or("no part is bound")?;
        self.part()?;
        Ok(self.body(Binding::Actor)?.lives(id))
    }
    /// What a binding holds of `key`: a body's own matter through its parts
    /// (ruling 504), the bound part's own ledger, or the site's.
    fn held(&self, b: Binding, key: &str) -> Result<u64> {
        match b {
            Binding::Place => Ok(value(&self.site.ok_or("site missing")?.accounts, key)),
            Binding::Part => Ok(value(&self.part()?.matter, key)),
            other => {
                let body = self.body(other)?;
                if crate::strain::is_rated(self.rules, key) {
                    return Ok(crate::strain::at(body, self.rules, self.tick));
                }
                Ok(crate::anatomy::held(body, self.rules, key))
            },
        }
    }
    /// The matter a binding holds in all, a body's parts' included.
    fn matter(&self, b: Binding) -> Result<u128> {
        match b {
            Binding::Place => Ok(mass(&self.site.ok_or("site missing")?.accounts, self.rules)),
            Binding::Part => Ok(mass(&self.part()?.matter, self.rules)),
            other => Ok(mass(&crate::anatomy::books(self.body(other)?), self.rules)),
        }
    }
}

/// Whether a query holds, and the reading a receipt records for it.
pub(crate) fn read(q: &Query, s: &Scene) -> Result<(bool, String)> {
    Ok(match q {
        Query::Project { .. } | Query::ProjectDecision | Query::InstitutionDecision | Query::Institution {..} =>
            return Err("project query requires its native simulation".into()),
        Query::Members { .. } | Query::MembersBelow { .. } | Query::MembersPer { .. } | Query::MembersPerHead { .. } | Query::FoodPerHead { .. } | Query::EdiblePerHead { .. } =>
            return Err("a count of members requires its native simulation".into()),
        Query::Sensed { .. } =>
            return Err("a sense reading requires its native simulation".into()),
        Query::FixingShare { tissue, budget, period, projected } => {
            if *budget == 0 || *period == 0 { return Err("fixing requires a positive budget and cadence".into()); }
            if *projected {
                let (cells, units) = crate::trophic::canopy_light::capture(s.body(Binding::Actor)?, tissue);
                let lit = crate::trophic::canopy_light::due(units, *budget, s.tick / period);
                return Ok((lit, format!("{units}/64 effective fixing cells from {cells} cells; full rate at {budget}")));
            }
            let (exposed, active) = crate::trophic::fixing_tissue(s.body(Binding::Actor)?, tissue);
            (crate::trophic::fixes_this_turn(active, *budget, s.tick / period), format!("{active} active of {exposed} exposed fixing cells; full rate at {budget}"))
        },
        Query::FixingCanopy => match crate::trophic::fixing_plate(s.body(Binding::Actor)?) {
            Some(id) => (true, format!("exposed fixing part {}", id.0)),
            None => (false, "no exposed fixing tissue".into()),
        },
        Query::EmptyBody => {
            let body = s.body(Binding::Actor)?;
            let empty = |ledger: &Ledger| ledger.iter().all(|(key, n)| *n == 0 || !matter(s.rules, key));
            let bodied = body.living().any(|(id, _)| body.bodied(id));
            let empty = if bodied { body.parts.values().all(|p| empty(&p.matter)) }
                else { empty(&body.accounts) };
            (empty, empty.to_string())
        },
        Query::Alive(Binding::Part) => {
            let v = s.part_lives()?;
            (v, v.to_string())
        },
        Query::Alive(b) => {
            let v = s.body(*b)?.alive;
            (v, v.to_string())
        },
        Query::Trait {
            who: Binding::Part,
            key,
        } => {
            let v = s.part()?.traits.contains(key);
            (v, v.to_string())
        },
        Query::Trait { who, key } => {
            let v = s.body(*who)?.traits.contains(key);
            (v, v.to_string())
        },
        Query::Account { who, key, at_least } => {
            let v = s.held(*who, key)?;
            (v >= *at_least, v.to_string())
        },
        Query::Below { who, key, amount } => {
            let v = s.held(*who, key)?;
            (v < *amount, v.to_string())
        },
        Query::Age { at_least } => {
            let v = s.tick.saturating_sub(s.body(Binding::Actor)?.born);
            (v >= *at_least, v.to_string())
        },
        Query::Condition { key, at_least } => {
            let v = s.site.and_then(|site| site.conditions.get(key));
            (v.is_some_and(|v| v >= at_least), format!("{v:?}"))
        },
        Query::Part {
            who,
            revision,
            part,
        } => {
            let b = s.body(*who)?;
            let id = PartId(u32::try_from(*part).unwrap_or(u32::MAX));
            let p = b.parts.get(&id);
            (
                b.body_revision == *revision && b.lives(id),
                format!("revision {}: {p:?}", b.body_revision),
            )
        },
        Query::SoilContact(_) => return Err("soil contact needs the resident geometry".into()),
        Query::PocketVacant => return Err("pocket vacancy needs the live relation graph".into()),
        Query::Related { kind } => {
            let v = (s.related)(kind)?;
            (v, v.to_string())
        },
        Query::Mood { at_least } => {
            let v = mood(s)?;
            (v >= *at_least, v.to_string())
        },
        Query::MoodBelow { amount } | Query::MigrationMotive { amount } => {
            let v = mood(s)?;
            (v < *amount, v.to_string())
        },
        Query::Holds { who, at_least } => {
            let v = s.matter(*who)?;
            (v >= u128::from(*at_least), v.to_string())
        },
        Query::HoldsBelow { who, amount } => {
            let v = s.matter(*who)?;
            (v < u128::from(*amount), v.to_string())
        },
        Query::Wounded { who, at_least } => {
            let v = crate::harm::wound_share(s.body(*who)?);
            (v >= *at_least, v.to_string())
        },
        Query::Computed(x) => {
            let v = computed(x, s)?;
            (v != 0, v.to_string())
        },
        Query::Routes {
            who,
            function,
            role,
        } => {
            let v = crate::systems::routes(s.body(*who)?, function, *role);
            (v, v.to_string())
        },
        Query::Pocket { who, run } => {
            let parts = crate::ecology::pocket::opening(s.body(*who)?, *run);
            (parts.is_some(), format!("{parts:?}"))
        }
        Query::Supplies { from, to, carried } => {
            let goods = crate::ecology::supplies(s.rules, s.body(*from)?, s.body(*to)?, *carried);
            (!goods.is_empty(), goods.join(", "))
        },
        Query::Trades { who, what } => {
            let v = crate::ecology::trades(s.body(*who)?, *what);
            (v, v.to_string())
        },
        Query::Takes { who, class } => {
            let v = crate::ecology::takes(s.body(*who)?, *class);
            (v, v.to_string())
        },
        // The address a receipt carries: which part, at which revision.
        Query::Expresses { function } => {
            let actor = s.body(Binding::Actor)?;
            match expressing(actor, function) {
                Some(id) => (
                    true,
                    format!("part {} at revision {}", id.0, actor.body_revision),
                ),
                None => (false, "no live part".into()),
            }
        },
    })
}

/// An expression's value as a scene shows it, a sum over parts reading a
/// body's living parts.
fn computed(x: &crate::rules::Expr, s: &Scene) -> Result<i64> {
    let mut read = |r: &Reading| -> Result<i64> {
        match (r, r.who()) {
            (Reading::Kept { .. }, _) => Err("a requirement keeps no values".into()),
            (Reading::Account { key, .. }, who) => {
                i64::try_from(s.held(who, key)?).map_err(|e| e.to_string())
            },
            (r, Binding::Part) => {
                let read = r.of_part(s.half()?, s.part()?, s.rules.body());
                Ok(i64::try_from(read).unwrap_or(i64::MAX))
            },
            (r, who) => Ok(body_reading(s.body(who)?, r, s.rules, s.lineages)),
        }
    };
    let mut parts = |who: Binding| -> Result<(Vec<(Half, Part)>, BodyRules)> {
        let body = s.body(who)?;
        Ok((body.sized(), s.rules.body()))
    };
    let mut draw = |_: u64, _: u8| -> Result<u64> { Err("a requirement draws nothing".into()) };
    x.eval_in(&mut read, &mut draw, &mut parts)
}

/// The actor's mood, read and never kept: the weights of the needs that
/// hold for it (ruling 227).
pub(crate) fn mood(s: &Scene) -> Result<i64> {
    let actor = s.body(Binding::Actor)?;
    let mut total = 0i64;
    for need in needs(s.rules) {
        if need.traits.iter().all(|t| actor.traits.contains(t)) && read(&need.query, s)?.0 {
            total = total.checked_add(need.weight).ok_or("mood overflow")?;
        }
    }
    Ok(total)
}

/// What eating `amount` takes of a ledger's matter (ruling 287): each
/// matter account's exact share floored, the units left over going to the
/// largest remainders, ties in key order. Takes it all when it holds less.
pub(crate) fn share(ledger: &Ledger, rules: &Rules, amount: u64) -> Ledger {
    let matter: Vec<(&Key, u64)> = ledger
        .iter()
        .filter(|(k, v)| {
            **v > 0 && matches!(rules.accounts.get(*k), Some(AccountKind::Matter { .. }))
        })
        .map(|(k, v)| (k, *v))
        .collect();
    let total: u128 = matter.iter().map(|(_, v)| u128::from(*v)).sum();
    let wanted = u128::from(amount).min(total);
    if wanted == total {
        return matter.into_iter().map(|(k, v)| (k.clone(), v)).collect();
    }
    let mut taken: Vec<(Key, u64, u128)> = matter
        .iter()
        .map(|(k, v)| {
            let product = u128::from(*v) * wanted;
            ((*k).clone(), (product / total) as u64, product % total)
        })
        .collect();
    let assigned: u128 = taken.iter().map(|t| u128::from(t.1)).sum();
    let mut order: Vec<usize> = (0..taken.len()).collect();
    // A stable sort keeps key order among equal remainders.
    order.sort_by(|a, b| taken[*b].2.cmp(&taken[*a].2));
    for &i in order.iter().take((wanted - assigned) as usize) {
        taken[i].1 += 1;
    }
    taken
        .into_iter()
        .filter(|t| t.1 > 0)
        .map(|(k, v, _)| (k, v))
        .collect()
}

/// The states an effect writes. A crowd's parties stand for every member of
/// one state at once: the members' shared state changes once for all, and
/// a ledger they share with others, the site's, carries each of them.
pub(crate) trait Parties {
    /// Checks a binding resolves to a ledger, as a transform does before
    /// it takes or gives anything.
    fn reach(&mut self, who: Binding) -> Result<()>;
    /// What one member's share of a binding's ledger holds of `key`.
    fn held(&mut self, who: Binding, key: &str) -> Result<u64>;
    fn take(&mut self, who: Binding, key: &str, amount: u64) -> Result<()>;
    /// Only upkeep reassesses the body's last rent shortfall.
    fn upkeep(&self) -> bool;
    /// A body payment whose precise part debits a route already decided.
    fn take_parts(&mut self, key: &str, parts: Vec<(PartId, u64)>) -> Result<()>;
    fn give(&mut self, who: Binding, key: &str, amount: u64) -> Result<()>;
    fn body(&mut self, who: Binding) -> Result<&mut Entity>;
    /// The tick the act is done at.
    fn tick(&self) -> Tick;
    /// The actor's body and the part the process binds in it.
    fn part(&mut self) -> Result<(&mut Entity, PartId)>;
    /// Moves a condition at the site.
    fn shift(&mut self, key: &str, delta: i64) -> Result<()>;
    /// Effective development of this actor, including staged switches.
    fn effective(&self) -> Result<crate::lineage::continuity::EffectiveDevelopment>;
    /// What a lineage's bodies develop from (ruling 478).
    fn development(&mut self, lineage: &str) -> Result<Development> {
        Err(format!("{lineage}'s bodies cannot grow here"))
    }
    /// How many of `lineage`'s bodies share the actor's place.
    fn crowd(&self, _lineage: &str) -> u32 {
        0
    }
    fn lineage_trait(&self, _lineage: &str, _key: &str) -> bool {
        false
    }
    /// A lineage's kingdom, empty where none is known (case 1232).
    fn kingdom(&self, _lineage: &str) -> Key {
        Key::new()
    }
    /// The part the act's bite landed on, where it bit.
    fn bitten(&self) -> Option<PartId> {
        None
    }
    /// Bounds what the act gives `who`'s parts from here on, part by part
    /// (581).
    fn bound(&mut self, who: Binding, caps: crate::anatomy::Caps) -> Result<()>;
    /// What `who` has room for of `key` within the act's bounds.
    fn room(&mut self, who: Binding, key: &str) -> Result<u64>;
}

#[cfg(test)]
mod tests;
