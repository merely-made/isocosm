use crate::{Founding, Result, generate::process, rules::*, simulation::Genesis};
use std::collections::BTreeMap;

mod admission;
mod budget;
mod categories;
mod deposit;
mod detritus;
mod dormant;
mod guard;
mod joint;
mod limits;
mod mutualism;
pub mod soil;
pub mod pocket;
mod nutrients;
mod real_time;
mod rot;
mod spoilage;
mod validate;
mod evidence;
mod run;
mod validated_run;
mod independence;
pub(crate) mod rates;
pub mod mass_law;
mod web;
pub mod world_time;
#[cfg(test)]
mod web_tests;
#[cfg(test)]
mod limits_tests;
#[cfg(test)]
mod rot_tests;
#[cfg(test)]
mod spoilage_tests;
#[cfg(test)]
mod spoilage_meal_tests;
#[cfg(test)]
mod categories_tests;
#[cfg(test)]
mod categories_meal_tests;
#[cfg(test)]
mod deposit_tests;
#[cfg(test)]
mod detritus_tests;
#[cfg(test)]
mod mutualism_tests;
#[cfg(test)]
mod mutualism_flow_tests;
#[cfg(test)]
mod nutrients_tests;
#[cfg(test)]
mod nutrients_flow_tests;
#[cfg(test)]
mod guard_tests;
#[cfg(test)]
mod guard_meal_tests;
pub(crate) use web::Role;
pub use web::Web;
pub use independence::*;
pub use rates::Rates;
pub use mass_law::MassLaw;
pub use limits::Limits;
pub use rot::{DECOMPOSER_BITES, Rot};
pub use categories::{Categories, tough};
pub use detritus::{DUNG, Detritus, left_by, takes};
pub use guard::{Guard, Ward};
pub use mutualism::{IN_PASSAGE, Mutualism, bargain, goods, supplies, trades};
pub use nutrients::{Nutrients, axis};
pub use spoilage::{Flesh, Spoilage};
pub use budget::Budget;
pub use joint::*;
pub use run::{run_joint, run_joint_validated};
pub use validated_run::{AdmittedJointRun, ValidatedJointRun};
pub(crate) use evidence::JointCapture;
pub(crate) use admission::validate_material_provenance;

const SUN: &str = "sim:energy";
pub(crate) const LIGHT: u64 = 500;
const STORE: u64 = 720 * LIGHT;
const LEVELS: [&str; 3] = crate::directing::found::LEVELS;
const SOIL_TURNS: &str = "turn:world:soil";
const KINGDOMS: [&str; 3] = ["kingdom:flora", "kingdom:fauna", "kingdom:myco"];

fn sunlight() -> Process {
    let mut sun = process(
        "ecology:sunlight",
        Causation::Agentless,
        vec![Effect::Sunlight {
            who: Binding::Place,
            account: SUN.into(),
            full: LIGHT,
        }],
    );
    sun.requires = vec![Query::Below {
        who: Binding::Place,
        key: SUN.into(),
        amount: STORE,
    }];
    sun.period = Some(1);
    sun.priority = -2;
    sun
}

fn canopy_requirement(founding: &Founding, producer: u32, cadence: u64) -> Option<Query> {
    let bodies = founding.bodies.as_ref()?;
    if bodies.fixing_budget > 0 {
        Some(Query::FixingShare { tissue: format!("matter:{producer}-0"), budget: bodies.fixing_budget, period: cadence, projected: founding.repertoire.is_some() })
    } else {
        bodies.canopy_growth.then_some(Query::FixingCanopy)
    }
}

pub(crate) fn seed_site(founding: &Founding, id: crate::schema::Id, site: &mut crate::schema::Site) -> Result<()> {
    if founding.stock_max == 0 || founding.sites == 0 { return Err("invalid ecological resource base".into()); }
    let supply = founding
        .population
        .checked_mul(founding.stock_max)
        .ok_or("soil supply overflow")?
        / u64::from(founding.sites);
    site.accounts.insert(
        "world:soil".into(),
        supply.checked_add(crate::draw(founding.seed, "soil", &[id]) % founding.stock_max)
            .ok_or("soil supply overflow")?,
    );
    site.accounts.insert(SUN.into(), STORE);
    if founding.ecology_rates == Rates::WorldTime {
        world_time::seed(site)?;
    }
    if founding.detritus.is_some() {
        detritus::seed(site);
    }
    if let Some(rule) = founding.nutrients {
        rule.validate()?;
        nutrients::seed(rule, founding.seed, id, site);
    }
    Ok(())
}

pub(crate) fn configure(founding: &Founding, g: &mut Genesis) -> Result<()> {
    g.rules
        .processes
        .retain(|id, _| !id.starts_with("process:cycle-"));
    for (&id, site) in &mut g.sites {
        seed_site(founding, id, site)?;
    }
    g.rules.processes.insert("ecology:sunlight".into(), sunlight());
    for group in g.population.groups.values_mut() {
        let e = group.entity_mut();
        if e.kingdom == "kingdom:world" {
            continue;
        }
        let i = e
            .lineage
            .strip_prefix("lineage:")
            .unwrap()
            .parse::<u32>()
            .map_err(|e| e.to_string())?;
        e.accounts
            .retain(|id, _| id == &format!("matter:{i}-0") || id == "world:soil");
        e.accounts
            .insert(format!("matter:{i}-0"), founding.stock_min + 2);
        let level = founding.role(i).level();
        let role = LEVELS[level];
        e.kingdom = founding.kingdom_key(i).into();
        e.traits.insert(role.into());
        g.rules.traits.insert(role.into());
    }
    let rates = founding.ecology_rates;
    let unit = g.rules.tick_microseconds();
    let minutes = |m: u64| crate::rules::minutes_ticks(m, unit);
    let body_driven = founding.composed();
    let producers = (0..founding.lineages).filter(|&i| founding.role(i) == Role::Producer).count();
    let sensing = founding.bodies.as_ref().is_some_and(|b| b.sensing);
    for i in 0..founding.lineages {
        let role = founding.role(i);
        let consumer = role.consumer();
        g.rules.traits.insert(LEVELS[role.level()].into());
        let body = format!("matter:{i}-0");
        let own = format!("ability:cycle-{i}");
        let lineage = format!("lineage:{i}");
        let mut upkeep = process(
            &format!("ecology:upkeep-{i}"),
            Causation::Transition,
            vec![
                Effect::Transform {
                    who: Binding::Actor,
                    take: BTreeMap::from([(body.clone(), 1)]),
                    give: BTreeMap::from([("world:soil".into(), 1)]),
                    conversion: None,
                },
                Effect::Transfer {
                    from: Binding::Actor,
                    to: Binding::Place,
                    account: "world:soil".into(),
                    amount: 1.into(),
                },
            ],
        );
        upkeep.requires.push(Query::Trait {
            who: Binding::Actor,
            key: own.clone(),
        });
        let predator = role == Role::Predator;
        let upkeep_every = rates.upkeep_period(role);
        upkeep.period = Some(if predator { (upkeep_every / 2).max(1) } else { upkeep_every });
        upkeep.priority = 20;
        g.rules.processes.insert(upkeep.id.clone(), upkeep);
        let mut death = process(
            &format!("ecology:death-{i}"),
            Causation::Transition,
            vec![Effect::Death],
        );
        death.requires.extend([
            Query::Trait {
                who: Binding::Actor,
                key: own.clone(),
            },
            Query::Below {
                who: Binding::Actor,
                key: body.clone(),
                amount: 1,
            },
        ]);
        death.period = Some(1);
        death.priority = 30;
        death.note = true;
        g.rules.processes.insert(death.id.clone(), death);
        let mut age = process(
            &format!("ecology:age-{i}"),
            Causation::Transition,
            vec![Effect::Death],
        );
        let lifespan = rates.lifespan(crate::draw(founding.seed, "lifespan", &[u64::from(i)]));
        age.requires.extend([
            Query::Trait {
                who: Binding::Actor,
                key: own.clone(),
            },
            Query::Age {
                at_least: minutes(lifespan),
            },
        ]);
        age.period = Some(1);
        age.priority = 31;
        age.note = true;
        if lifespan > rates::MATURE {
            let mut hazard = age.clone();
            hazard.id = format!("ecology:hazard-{i}");
            hazard.priority += 1;
            for q in &mut hazard.requires {
                if let Query::Age { at_least } = q {
                    *at_least = minutes(rates::MATURE);
                }
            }
            hazard.effects.clear();
            hazard.risk = Some(Risk {
                per_million: crate::rules::per_minute_per_tick(rates::HAZARD_PER_MILLION, unit),
                effects: vec![Effect::Death],
                aging: None,
            });
            g.rules.processes.insert(hazard.id.clone(), hazard);
        }
        g.rules.processes.insert(age.id.clone(), age);
        let child_mass = founding.stock_min.max(2);
        let mut birth = process(
            &format!("ecology:birth-{i}"),
            Causation::Transition,
            vec![Effect::Birth {
                brood: 1,
                provision: BTreeMap::from([(body.clone(), child_mass)]),
                scatter: None,
            }],
        );
        birth.requires.extend([
            Query::Trait {
                who: Binding::Actor,
                key: own.clone(),
            },
            Query::Account {
                who: Binding::Actor,
                key: body.clone(),
                at_least: rates.birth_gate(founding.stock_min, consumer),
            },
        ]);
        birth.period = Some(minutes(rates.birth_period(consumer) * if predator { 2 } else { 1 }));
        birth.priority = 40;
        birth.note = true;
        g.rules.processes.insert(birth.id.clone(), birth);
        if body_driven || role == Role::Producer {
            let mut grow = process(
                &format!("ecology:produce-{i}"),
                Causation::Transition,
                vec![
                    Effect::Transfer {
                        from: Binding::Place,
                        to: Binding::Actor,
                        account: SUN.into(),
                        amount: 1.into(),
                    },
                    Effect::Transfer {
                        from: Binding::Place,
                        to: Binding::Actor,
                        account: "world:soil".into(),
                        amount: 2.into(),
                    },
                    Effect::Transform {
                        who: Binding::Actor,
                        take: BTreeMap::from([("world:soil".into(), 2)]),
                        give: BTreeMap::from([(body.clone(), 2)]),
                        conversion: None,
                    },
                    Effect::Transform {
                        who: Binding::Actor,
                        take: BTreeMap::from([(SUN.into(), 1)]),
                        give: BTreeMap::new(),
                        conversion: None,
                    },
                ],
            );
            grow.requires.extend([
                Query::Trait {
                    who: Binding::Actor,
                    key: own.clone(),
                },
                Query::Condition {
                    key: "world:habitable".into(),
                    at_least: 1,
                },
            ]);
            let canopy = canopy_requirement(founding, i, minutes(2));
            grow.requires.extend(canopy.or_else(|| body_driven.then_some(Query::FixingCanopy)));
            if sensing {
                grow.requires.extend([
                    Query::Sensed { reading: "sense:light-share".into(), at_least: 1 },
                    Query::Sensed { reading: "sense:soil-share".into(), at_least: 2 },
                ]);
            }
            grow.period = Some(minutes(2));
            grow.priority = 0;
            if producers > 1 || (body_driven && founding.lineages > 1) {
                grow.turn = Some(SOIL_TURNS.into());
            }
            g.rules.processes.insert(grow.id.clone(), grow);
        }
        if role != Role::Producer {
            let prey = (0..founding.lineages)
                .filter(|&j| i != j && role.eats(founding.role(j)))
                .map(|j| format!("lineage:{j}"))
                .collect();
            let mut feed = process(
                &format!("ecology:feed-{i}"),
                Causation::Choice,
                vec![Effect::Eat {
                    from: Binding::Target,
                    amount: Amount::Fixed(rates.meal(consumer)),
                    into: body.clone(),
                    of: vec![],
                    whole: false,
                }],
            );
            feed.requires.extend([
                Query::Trait {
                    who: Binding::Actor,
                    key: own.clone(),
                },
                Query::Holds {
                    who: Binding::Target,
                    at_least: 1,
                },
            ]);
            feed.target = Some(Target {
                same_place: true,
                alive: Some(consumer),
                lineage: None,
                among: prey,
                weighted: true,
            });
            feed.period = Some(rates.feed_period(if body_driven { Role::Decomposer } else { role }));
            feed.priority = if body_driven { rates.feed_priority(Role::Decomposer) } else { rates.feed_priority(role) };
            g.rules.processes.insert(feed.id.clone(), feed);
        }
        g.lineages
            .get_mut(&lineage)
            .unwrap()
            .traits
            .insert(LEVELS[role.level()].into());
        g.lineages.get_mut(&lineage).unwrap().kingdom = founding.kingdom_key(i).into();
    }
    if rates == Rates::WorldTime {
        world_time::configure(founding, g)?;
    }
    Ok(())
}

pub(crate) fn finish(founding: &Founding, g: &mut Genesis) -> Result<()> {
    mass_law::apply(founding, g)?;
    if founding.ecology_rates != Rates::WorldTime {
        dormant::flat(founding, g)?;
    }
    limits::apply(founding, g)?;
    rot::apply(founding, g)?;
    spoilage::apply(founding, g)?;
    categories::apply(founding, g)?;
    guard::apply(founding, g)?;
    mutualism::apply(founding, g)?;
    detritus::apply(founding, g)?;
    nutrients::apply(founding, g)?;
    pocket::apply(founding, g)?;
    crate::repertoire::apply(founding, g)?;
    real_time::apply(founding, g)?;
    if founding.bodies.as_ref().is_some_and(|b| b.fixing_budget > 0) {
        for p in g.rules.processes.values_mut() {
            for q in &mut p.requires {
                if let Query::FixingShare { period, .. } = q {
                    *period = p.period.ok_or("cell-scaled growth needs a scheduled process")?;
                }
            }
        }
    }
    Ok(())
}
