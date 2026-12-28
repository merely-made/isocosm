use crate::{Founding, Result, rules::*, schema::*, simulation::Genesis};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Played {
    pub lineage: u32,
    pub region_sites: u32,
}

const WOUNDED: u64 = 25;

const MINDS: PolicyVariation = PolicyVariation { founding: 8, expression: 4, candidates: 2 };

pub const LEVELS: [&str; 3] = ["life:producer", "life:consumer", "life:decomposer"];

pub(crate) fn found(f: &Founding, g: &mut Genesis, played: Played) -> Result<()> {
    if played.lineage >= f.lineages || played.region_sites == 0 {
        return Err("the played lineage or its region is outside the founding".into());
    }
    let mut i = played.lineage;
    if f.density.is_some() {
        let present: BTreeSet<&str> = g.population.groups.values()
            .filter(|group| group.entity.alive && group.count > 0)
            .map(|group| group.entity.lineage.as_str())
            .collect();
        if !present.contains(format!("lineage:{i}").as_str())
            && let Some(other) = (0..f.lineages)
                .filter(|n| present.contains(format!("lineage:{n}").as_str()))
                .min_by_key(|n| (f.kingdom_key(*n) != crate::generate::FoundingForm::Animal.key(), *n))
        {
            i = other;
            if let Some(declared) = &mut g.founding {
                declared.played = Some(Played { lineage: i, ..played });
            }
        }
    }
    let lineage = format!("lineage:{i}");
    let composed = f.composed();
    for group in g.population.groups.values_mut() {
        let of = &group.entity.lineage;
        if *of == lineage || (composed && of.starts_with("lineage:")) {
            group.entity_mut().method = Method::Deliberative;
        }
    }
    let rules = &mut g.rules;
    let strain: Key = "sim:strain".into();
    rules
        .accounts
        .entry(strain.clone())
        .or_insert(AccountKind::Strain);
    let hunger = |j: u32| Need {
        traits: BTreeSet::from([format!("ability:cycle-{j}")]),
        query: Query::Below {
            who: Binding::Actor,
            key: format!("matter:{j}-0"),
            amount: f.stock_min + 2,
        },
        weight: -10,
    };
    let mind = rules.mind.get_or_insert_with(|| Mind {
        strain,
        needs: vec![],
        bearing: 100,
        bearing_traits: BTreeMap::new(),
        rise: 0,
        rise_traits: BTreeMap::new(),
        stake: 0,
        rate: None,
    });
    if composed {
        let rows = crate::catalog::catalog().needs().iter();
        mind.needs.extend(rows.map(|n| Need { traits: BTreeSet::new(), query: n.when.clone(), weight: n.weight }));
    } else {
        mind.needs.extend((0..f.lineages).map(hunger));
        mind.needs.push(Need {
            traits: BTreeSet::new(),
            query: Query::Wounded {
                who: Binding::Actor,
                at_least: WOUNDED,
            },
            weight: -10,
        });
    }
    let needs = mind.needs.len();
    let pick = |domain: &str, r: [u64; 2]| r[0] + crate::draw(f.seed, domain, &[0]) % (r[1] - r[0] + 1);
    let (low_mood, build, bleed) =
        (pick("mind-low-mood", Mind::LOW_MOOD), pick("mind-build", Mind::BUILD), pick("mind-bleed", Mind::BLEED));
    if mind.bodily() {
        mind.rate = Some(Rate { low_mood, build, bleed });
    } else {
        let keeping = mind.strain_processes(low_mood, build, bleed);
        rules
            .processes
            .extend(keeping.into_iter().map(|p| (p.id.clone(), p)));
    }
    let mut slots = BTreeMap::new();
    for level in LEVELS.into_iter().filter(|l| rules.traits.contains(*l)) {
        let founded: u128 = g
            .population
            .groups
            .values()
            .filter(|c| c.entity.traits.contains(level))
            .map(|c| {
                crate::meaning::mass(&crate::anatomy::books(&c.entity), rules) * u128::from(c.count)
            })
            .sum();
        let slot = (founded * u128::from(played.region_sites)).div_ceil(u128::from(f.sites.max(1)));
        slots.insert(level.into(), slot.max(1));
    }
    for i in 0..f.lineages {
        if let Some(l) = g.lineages.get_mut(&format!("lineage:{i}")) {
            l.decides = Some(crate::ecology::rates::DECIDES[f.role(i).level()]);
        }
    }
    migrate(g)?;
    if composed {
        let seed = g.dynamics_seed();
        for (key, l) in g.lineages.iter_mut().filter(|(_, l)| l.decides.is_some() && l.policy.is_none()) {
            let drawn = crate::draw(seed, &format!("policy:founding:{key}"), &[]);
            l.policy = Some(super::policy::LineagePolicy::founding(needs).varied(drawn, MINDS.founding));
        }
        for (&first, cohort) in &mut g.population.groups {
            let of = &cohort.entity.lineage;
            if cohort.entity.drawn.is_none()
                && g.lineages.get(of).is_some_and(|l| l.policy.is_some() || l.form.is_some())
            {
                cohort.entity_mut().drawn = Some(crate::draw(seed, "policy:expression", &[first]));
            }
        }
    }
    let rules = &mut g.rules;
    rules.directing = Some(Directing {
        slots,
        draft: composed.then(Draft::default),
        sheet: composed,
        drift: composed,
        movement_ties: MovementTies::Seeded,
        policy: if composed { MINDS } else { Default::default() },
        learning: composed.then(Learning::default),
        ..Directing::default()
    });
    if let Some(settings) = &f.movement {
        g.found_movement(settings.clone())?;
    }
    Ok(())
}

fn migrate(g: &mut Genesis) -> Result<()> {
    let mut moves = Vec::new();
    for path in g.passages() {
        let mut p = crate::generate::process(&path.name, Causation::Choice, vec![path.step]);
        p.requires.extend(path.origin);
        p.requires.push(Query::MigrationMotive { amount: 0 });
        p.period = Some(path.period);
        moves.push(p);
    }
    if g.rules.processes.len() + moves.len() > g.rules.limits.processes {
        return Err("a move per route exceeds the world's process limit".into());
    }
    g.rules
        .processes
        .extend(moves.into_iter().map(|p| (p.id.clone(), p)));
    Ok(())
}
