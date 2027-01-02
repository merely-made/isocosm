use super::*;
use crate::{
    ecology::Flesh,
    meaning::mass,
    mosaic::ports::admission::{Cause, Eaten, Source},
    process::DeadClass,
    rules::Amount,
    trophic,
};
use audit::Family;

const FIX: &str = "function:fix";

pub(super) fn capture(e: &Entity, tissue: &str, projected: bool, budget: u32) -> (u64, u64) {
    let (held, max) = if projected {
        (trophic::canopy_light::capture(e, tissue).1, u64::from(budget) * 64)
    } else {
        (trophic::fixing_tissue(e, tissue).1, u64::from(budget))
    };
    (held.min(max), max.max(1))
}

fn backed(e: &Entity, tissue: &str) -> Entity {
    let mut full = e.clone();
    for part in full.parts.values_mut() {
        let cells = u64::from(part.cells.get(FIX).copied().unwrap_or(0));
        if cells > part.matter.get(tissue).copied().unwrap_or(0) {
            Arc::make_mut(part).matter.insert(tissue.into(), cells);
        }
    }
    full
}

fn eligible(p: &Process, e: &Entity) -> bool {
    p.requires.iter().all(|q| match q {
        Query::Trait { who: Binding::Actor, key } => e.traits.contains(key),
        Query::Takes { who: Binding::Actor, class } => ecology::takes(e, *class),
        Query::Trades { who: Binding::Actor, what } => ecology::trades(e, *what),
        Query::FixingCanopy => trophic::fixing_plate(e).is_some(),
        Query::FixingShare { tissue, projected, budget, .. } => {
            capture(&backed(e, tissue), tissue, *projected, *budget).0 > 0
        },
        _ => true,
    })
}

fn cap(p: &Process) -> Option<u64> {
    p.requires
        .iter()
        .filter_map(|q| match q {
            Query::Below { who: Binding::Actor, amount, .. } => Some(*amount),
            _ => None,
        })
        .min()
}

fn crowd(p: &Process) -> Option<Crowd> {
    p.requires.iter().find_map(|q| match q {
        Query::MembersBelow { among, amount } => Some(Crowd { among: Arc::new(among.clone()), amount: *amount }),
        _ => None,
    })
}

fn habitable(p: Option<&Process>) -> bool {
    p.is_some_and(|p| p.requires.iter().any(|q| matches!(q, Query::Condition { key, at_least } if key == "world:habitable" && *at_least > 0)))
}

fn age(p: &Process) -> Option<Tick> {
    p.requires.iter().find_map(|q| match q {
        Query::Age { at_least } => Some(*at_least),
        _ => None,
    })
}

pub(in super::super) fn index(e: &Entity) -> Result<&str> {
    e.traits
        .iter()
        .find_map(|t| t.strip_prefix("ability:cycle-"))
        .or_else(|| e.lineage.strip_prefix("lineage:"))
        .ok_or_else(|| format!("no ecological process index for {}", e.lineage))
}

fn uptake(e: &Entity, production: Option<&Process>) -> Result<Uptake> {
    let mut light = 0;
    let mut cost = [0; 4];
    let mut fixing = (1, 1);
    let mut full = 1;
    let mut canopy = None;
    if let Some(p) = production {
        for q in &p.requires {
            if let Query::FixingShare { tissue, budget, projected, .. } = q {
                fixing = capture(e, tissue, *projected, *budget);
                full = capture(&backed(e, tissue), tissue, *projected, *budget).0;
                canopy = Some((*projected, *budget));
            }
        }
        for effect in &p.effects {
            if let Effect::Transfer { from: Binding::Place, to: Binding::Actor, account, amount, .. } = effect {
                if account == "sim:energy" {
                    light = amount.resolved()?;
                } else if let Some(a) = (0..4).find(|&a| account == &ecology::axis(a)) {
                    cost[a as usize] = amount.resolved()?;
                } else {
                    return Err(format!("{}: unknown growth input {account}", p.id));
                }
            }
        }
    }
    Ok(Uptake { light, cost, fixing, full, canopy })
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

pub(super) fn biology(rules: &Rules, lineages: &BTreeMap<Key, Lineage>, e: &Entity) -> Result<Biology> {
    let id = index(e)?;
    let r = rules;
    let lineage = lineages.get(&e.lineage).ok_or("missing lineage")?;
    let tissue = format!("matter:{id}-0");
    let get = |prefix: &str| r.processes.get(&format!("{prefix}-{id}")).filter(|p| eligible(p, e));
    let period = |p: &Process| p.period.unwrap_or(1).max(1);
    let feed = get("ecology:feed").filter(|p| p.feeding_part(e).is_ok());
    let birth = get("ecology:birth");
    let hazard = get("ecology:hazard");
    let wake = r.processes.get(&format!("ecology:wake-{id}"));
    let dormant = r.processes.get(&format!("ecology:dormant-upkeep-{id}"));
    let upkeep = get("ecology:upkeep");
    let mut expense = 0u64;
    if let Some(p) = upkeep {
        for effect in &p.effects {
            let cost = match effect {
                Effect::Transform { who: Binding::Actor, take, .. } => {
                    u64::try_from(mass(take, r)).map_err(|_| "upkeep overflow")?
                },
                Effect::Spend { amount, .. } => amount.resolved()?,
                _ => 0,
            };
            expense = expense.checked_add(cost).ok_or("maintenance overflow")?;
        }
    }
    if get("guard:rent").is_some()
        && let Some(guard) = r.guard
    {
        let held = e
            .living()
            .map(|(_, p)| {
                ["function:support", "function:secrete"]
                    .iter()
                    .map(|&k| u64::from(p.cells.get(k).copied().unwrap_or(0)))
                    .sum::<u64>()
            })
            .sum::<u64>();
        expense = expense
            .checked_add(held.div_ceil(u64::from(guard.rent_cells.max(1))))
            .ok_or("guard expense overflow")?;
    }
    let production = get("ecology:produce");
    let exchange = get("mutualism:exchange");
    let (child, brood, scatter, seed) = match birth {
        None => (0, 1, None, false),
        Some(p) => {
            let (child, brood, scatter) = p
                .effects
                .iter()
                .find_map(|effect| match effect {
                    Effect::Birth { provision, scatter, brood } if provision.keys().all(|k| *k == tissue) => {
                        Some((provision.get(&tissue).copied()?, *brood, scatter.clone()))
                    },
                    _ => None,
                })
                .filter(|&(n, brood, _)| n > 0 && brood > 0 && p.risk.is_none())
                .ok_or_else(|| format!("{}: a birth the day cannot count", p.id))?;
            (child, brood, scatter, r.dormancy.as_ref().is_some_and(|d| d.seeds.contains_key(&p.id)))
        },
    };
    let gate = birth
        .and_then(|p| {
            p.requires
                .iter()
                .filter_map(|q| match q {
                    Query::Account { who: Binding::Actor, at_least, .. } => Some(*at_least),
                    _ => None,
                })
                .max()
        })
        .unwrap_or(0)
        .max(child.saturating_add(1));
    let paces = feed.is_some_and(|p| p.causation == crate::rules::Causation::Choice);
    let decides = if paces { lineage.decides.unwrap_or(1).max(1) } else { 1 };
    let mut meal = feed.map(|p| p.meal_demand(lineage.decides)).transpose()?.unwrap_or(0);
    if let Some(p) = feed {
        let prefix = format!("{}-", p.id);
        for (key, extra) in r.processes.range(prefix.clone()..).take_while(|(k, _)| k.starts_with(&prefix)) {
            if !eligible(extra, e) {
                continue;
            }
            audit::known(Family::Feed, extra, &tissue)?;
            if extra.target != p.target
                || extra.port_feeding != p.port_feeding
                || period(extra) != period(p)
                || cap(extra) != cap(p)
            {
                return Err(format!("{key} needs a separate feeding opportunity"));
            }
            meal = meal.checked_add(extra.meal_demand(lineage.decides)?).ok_or("combined meal overflow")?;
        }
    }
    let dung = get("detritus:eat").filter(|_| ecology::takes(e, DeadClass::Dung));
    let own = |name: String| r.processes.get(&name);
    let run = [
        (Family::Upkeep, upkeep),
        (Family::Upkeep, get("guard:rent")),
        (Family::Upkeep, dormant),
        (Family::Death, get("ecology:death")),
        (Family::Death, own(format!("ecology:dormant-death-{id}"))),
        (Family::Age, get("ecology:age")),
        (Family::Hazard, hazard),
        (Family::Birth, birth),
        (Family::Feed, feed),
        (Family::Produce, production),
        (Family::Exchange, exchange),
        (Family::Assimilate, get("mutualism:assimilate")),
        (Family::Dung, dung),
        (Family::Wake, wake),
    ];
    for (family, p) in run.into_iter().filter_map(|(family, p)| Some((family, p?))) {
        audit::known(family, p, &tissue)?;
    }
    let scarce = format!("nutrients:tuned-{id}-");
    for (_, p) in r.processes.range(scarce.clone()..).take_while(|(k, _)| k.starts_with(&scarce)).filter(|(_, p)| eligible(p, e)) {
        audit::known(Family::Tuned, p, &tissue)?;
    }
    let risk = hazard.and_then(|p| p.risk.as_ref());
    let (grows, trades) = (uptake(e, production)?, uptake(e, exchange)?);
    if grows.canopy.zip(trades.canopy).is_some_and(|(a, b)| a != b) {
        return Err(format!("{}: growth and exchange read the canopy by different rules", e.lineage));
    }
    Ok(Biology {
        lineage: e.lineage.clone(),
        line: id.split('-').next().and_then(|n| n.parse().ok()).unwrap_or(u64::MAX),
        held: anatomy::held(e, r, &tissue),
        reserve: anatomy::own(r, &e.lineage).reserve.is_some(),
        tissue,
        upkeep: expense,
        upkeep_period: upkeep.map_or(0, period),
        feed_period: feed.map_or(0, |p| period(p) / gcd(period(p), decides) * decides),
        feed_paced: paces,
        meal,
        fullness: feed.and_then(cap).unwrap_or(u64::MAX),
        gate,
        child,
        brood,
        birth: birth.map(|p| p.id.clone()),
        scatter,
        birth_period: birth.map_or(0, period),
        breeds_below: birth.and_then(crowd),
        maturity: birth.and_then(age).unwrap_or(0),
        semelparous: e.traits.contains(crate::bodied::SEMELPAROUS),
        seed,
        wake: wake.and_then(|p| p.risk.as_ref()).map_or(0, |r| u64::from(r.per_million)),
        wake_period: wake.map_or(0, period),
        wakes_below: wake.and_then(crowd),
        resting_period: dormant.map_or(0, period),
        lifespan: get("ecology:age").and_then(age).unwrap_or(0),
        hazard_start: hazard.and_then(age).unwrap_or(0),
        hazard: risk.map_or(0, |r| u64::from(r.per_million)),
        hazard_period: hazard.map_or(0, period),
        aging: risk.and_then(|r| r.aging),
        production_period: production.map_or(0, period),
        production: grows,
        trade: trades,
        needs_habitable: [habitable(production), habitable(exchange), habitable(wake)],
        tuned: r
            .processes
            .get(&format!("nutrients:tuned-{id}-0"))
            .filter(|p| eligible(p, e))
            .map_or(0, period),
        exchange: exchange.map_or(0, period),
        takes_dung: dung.map_or(0, period),
        dung_cap: dung.and_then(cap).unwrap_or(0),
        leaves_dung: e.kingdom == "kingdom:fauna",
        rot: r.processes.get(&format!("ecology:rot-{id}")).filter(|_| e.lineage.strip_prefix("lineage:") == Some(id)).map_or(0, period),
        decides: lineage.decides.unwrap_or(1).max(1),
        cells: crate::harm::cells(e),
        limb: crate::harm::least_limb(e).map_or(0, |limb| crate::harm::part_cells(e, limb)),
    })
}

pub(super) fn motive(p: &Process, among: Option<i64>) -> Result<i64> {
    let mut motive = None;
    for q in &p.requires {
        match q {
            Query::Alive(Binding::Actor) => {},
            Query::Condition { key, at_least: 1 } if key.starts_with("site:") => {},
            Query::MigrationMotive { amount } if motive.is_none() => motive = Some(*amount),
            _ => return Err(format!("{}: its {} requirement has no daily form", p.id, audit::kind(q))),
        }
    }
    let motive = motive.ok_or_else(|| format!("{}: a move with no motive has no daily form", p.id))?;
    if among.is_some_and(|other| other != motive) {
        return Err("the world's moves are taken at more than one mood".into());
    }
    Ok(motive)
}

pub(super) fn mood(rules: &Rules, lineages: &BTreeMap<Key, Lineage>, e: &Entity, tissue: &str, held: u64) -> Mood {
    let related = |_: &Key| -> Result<bool> { Err("no target".into()) };
    let scene = crate::meaning::Scene {
        actor: Some(e),
        target: crate::meaning::Named::Unnamed,
        part: None,
        site: None,
        tick: 0,
        related: &related,
        rules,
        lineages: Some(lineages),
    };
    let all = u64::try_from(crate::meaning::mass(&anatomy::books(e), rules)).unwrap_or(u64::MAX);
    let other = all.saturating_sub(held);
    let (mut base, mut below) = (0i64, Vec::new());
    for need in crate::meaning::needs(rules).iter().filter(|n| n.traits.iter().all(|t| e.traits.contains(t))) {
        match &need.query {
            Query::HoldsBelow { who: Binding::Actor, amount } => below.push((amount.saturating_sub(other), need.weight)),
            Query::Below { who: Binding::Actor, key, amount } if key == tissue => below.push((*amount, need.weight)),
            q if crate::meaning::read(q, &scene).is_ok_and(|r| r.0) => base = base.saturating_add(need.weight),
            _ => {},
        }
    }
    Mood { base, below: below.into() }
}

pub(super) fn links(rules: &Rules, lineages: &BTreeMap<Key, Lineage>, e: &Entity, target: &Entity) -> Result<[u64; 2]> {
    let mut out = [0; 2];
    let Some(feed) = rules.processes.get(&format!("ecology:feed-{}", index(e)?)) else { return Ok(out) };
    let Some(selector) = &feed.target else { return Ok(out) };
    if !selector.same_place
        || selector.lineage.as_ref().is_some_and(|l| *l != target.lineage)
        || (!selector.among.is_empty() && !selector.among.contains(&target.lineage))
    {
        return Ok(out);
    }
    let of = match feed.effects.first() {
        Some(Effect::Eat { of, whole: false, amount: Amount::Fixed(_), .. }) => of,
        _ => return Err(format!("{} requires individual resolution", feed.id)),
    };
    for (d, slot) in out.iter_mut().enumerate() {
        let alive = d == 0;
        if selector.alive.is_some_and(|a| a != alive) {
            continue;
        }
        let mut prey = target.clone();
        prey.alive = alive;
        let weight = if feed.port_feeding.is_some() {
            let intake = feed
                .feeding_part(e)?
                .and_then(|id| e.parts.get(&id))
                .and_then(|p| crate::mosaic::ports::active(p));
            let mut weight = 0u128;
            for part in feed.food_offerings(e, &prey, rules, lineages)? {
                let resistance = match (rules.guard, intake, part.part) {
                    (Some(guard), Some(port), Some(id)) if alive => guard.resisted(&prey, id, guard.attack(port)),
                    _ => 0,
                };
                weight += mass(&part.offered, rules) * (10 - resistance) as u128;
            }
            weight
        } else {
            let food = crate::schedule::edible(&anatomy::books(&prey), of);
            mass(&food, rules) * 10
        };
        if weight > 0 {
            *slot = if selector.weighted { u64::try_from(weight).map_err(|_| "diet weight overflow")? } else { 1 };
        }
    }
    Ok(out)
}

pub(super) fn harms(rules: &Rules, lineages: &BTreeMap<Key, Lineage>, e: &Entity, target: &Entity) -> Result<[Option<Cause>; 2]> {
    let mut out = [None; 2];
    let Some(feed) = rules.processes.get(&format!("ecology:feed-{}", index(e)?)) else { return Ok(out) };
    let intake = feed.feeding_part(e)?.and_then(|id| e.parts.get(&id)).and_then(|p| crate::mosaic::ports::active(p));
    let (Some(port), true) = (intake, feed.port_feeding.is_some()) else { return Ok(out) };
    let port = port.with_tolerance_bits(crate::mosaic::ports::ports(e).tolerance_bits());
    for (slot, (alive, flesh)) in out.iter_mut().zip([(true, Flesh::Fresh), (false, Flesh::Aged)]) {
        let mut prey = target.clone();
        prey.alive = alive;
        for part in feed.food_offerings(e, &prey, rules, lineages)? {
            let eaten = Eaten::part(&prey, part.part, rules);
            for key in part.offered.keys() {
                *slot = slot.or(Source::of(key, eaten, rules, lineages)?.harms(port, flesh));
            }
        }
    }
    Ok(out)
}
