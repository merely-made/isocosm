use super::{Mutualism, SOIL, SUN, matter};
use crate::{
    Founding, Result,
    ecology::nutrients,
    generate::process,
    process::Carried,
    rules::*,
    schema::{Entity, Ledger, Tick},
    simulation::Genesis,
};

pub const IN_PASSAGE: &str = "world:exchange";

#[must_use]
pub fn goods(e: &Entity) -> [u16; 2] {
    let ports = e.living().filter_map(|(_, p)| crate::mosaic::ports::active(p));
    ports.fold([0, 0], |[gives, takes], port| [gives | port.emitted(), takes | port.admitted()])
}

#[must_use]
pub fn supplies<'r>(rules: &'r Rules, from: &Entity, to: &Entity, carried: Carried) -> Vec<&'r str> {
    let Some(table) = rules.repertoire.as_ref().map(|r| &r.goods) else { return Vec::new() };
    let passing = goods(from)[0] & goods(to)[1];
    let named = table.iter().enumerate().filter(|(i, good)| good.carried == carried && passing & (1 << i) != 0);
    named.map(|(_, good)| good.key.as_str()).collect()
}

#[must_use]
pub fn bargain<'r>(rules: &'r Rules, a: &Entity, b: &Entity) -> Option<[Vec<&'r str>; 2]> {
    let legs = [supplies(rules, a, b, Carried::Tissue), supplies(rules, b, a, Carried::Ground)];
    legs.iter().all(|leg| !leg.is_empty()).then_some(legs)
}

pub(super) fn install(f: &Founding, g: &mut Genesis, rule: Mutualism) -> Result<()> {
    let turns = 2 * f.lineages as usize;
    if g.rules.processes.len() + turns > g.rules.limits.processes {
        return Err("partner exchanges exceed the world's process limit".into());
    }
    g.rules.accounts.insert(
        IN_PASSAGE.into(),
        AccountKind::Matter { lineage: "world:ground".into(), reserve: false, provision: false },
    );
    let every = minutes_ticks(rule.period, g.rules.tick_microseconds());
    for line in 0..f.lineages {
        for p in [exchange(f, line, &rule, every)?, assimilate(line, &rule, every)] {
            g.rules.processes.insert(p.id.clone(), p);
        }
    }
    g.rules.mutualism = Some(rule);
    Ok(())
}

fn lineage_actor(line: u32) -> Query {
    Query::Trait { who: Binding::Actor, key: format!("ability:cycle-{line}") }
}

fn ground_mix(f: &Founding, line: u32, rule: &Mutualism, lots: u64) -> Result<(Ledger, Vec<Effect>)> {
    let mut mix = Ledger::new();
    let mut returns = Vec::new();
    if let Some(soil) = f.nutrients {
        for axis in 0..soil.axes {
            let n = soil.need(line, axis).checked_mul(lots).ok_or("exchange quantity overflow")?;
            if n > 0 {
                mix.insert(nutrients::axis(axis), n);
                if axis > 0 {
                    returns.push(Effect::Condition {
                        key: nutrients::owed(axis),
                        delta: i64::try_from(n).map_err(|_| "exchange quantity overflow")?,
                    });
                }
            }
        }
    } else {
        mix.insert(SOIL.into(), rule.nutrient);
    }
    Ok((mix, returns))
}

fn exchange(f: &Founding, line: u32, rule: &Mutualism, every: Tick) -> Result<Process> {
    let tissue = matter(line);
    let lots = (rule.nutrient / 2).max(1);
    let (mix, returns) = ground_mix(f, line, rule, lots)?;
    let fixed = mix.values().try_fold(0u64, |sum, &n| sum.checked_add(n)).ok_or("exchange yield overflow")?;
    let mut exchange = process(&format!("mutualism:exchange-{line}"), Causation::Transition, vec![]);
    exchange.target = Some(Target {
        same_place: true,
        alive: Some(true),
        lineage: None,
        among: Default::default(),
        weighted: true,
    });
    exchange.period = Some(every);
    exchange.priority = 1;
    exchange.requires.extend([
        lineage_actor(line),
        Query::Supplies { from: Binding::Actor, to: Binding::Target, carried: Carried::Tissue },
        Query::Supplies { from: Binding::Target, to: Binding::Actor, carried: Carried::Ground },
        Query::Account { who: Binding::Actor, key: tissue.clone(), at_least: rule.sugar },
        Query::Account { who: Binding::Place, key: SUN.into(), at_least: lots },
    ]);
    exchange.requires.push(crate::ecology::canopy_requirement(f, line, every).unwrap_or(Query::FixingCanopy));
    for (account, &n) in &mix {
        exchange.requires.push(Query::Account { who: Binding::Place, key: account.clone(), at_least: n });
        exchange.effects.push(Effect::Transfer {
            from: Binding::Place,
            to: Binding::Actor,
            account: account.clone(),
            amount: n.into(),
        });
    }
    exchange.effects.extend([
        Effect::Transform {
            who: Binding::Actor,
            take: [(tissue.clone(), rule.sugar)].into(),
            give: [(IN_PASSAGE.into(), rule.sugar)].into(),
            conversion: None,
        },
        Effect::Transfer {
            from: Binding::Actor,
            to: Binding::Target,
            account: IN_PASSAGE.into(),
            amount: rule.sugar.into(),
        },
        Effect::Transfer { from: Binding::Place, to: Binding::Actor, account: SUN.into(), amount: lots.into() },
        Effect::Transform {
            who: Binding::Actor,
            take: mix,
            give: [(tissue.clone(), fixed)].into(),
            conversion: None,
        },
        Effect::Transform {
            who: Binding::Actor,
            take: [(SUN.into(), lots)].into(),
            give: Ledger::new(),
            conversion: None,
        },
    ]);
    exchange.effects.extend(returns);
    Ok(exchange)
}

fn assimilate(line: u32, rule: &Mutualism, every: Tick) -> Process {
    let tissue = matter(line);
    let mut consume = process(
        &format!("mutualism:assimilate-{line}"),
        Causation::Transition,
        vec![
            Effect::Transform {
                who: Binding::Actor,
                take: [(IN_PASSAGE.into(), rule.sugar)].into(),
                give: [(tissue.clone(), rule.sugar)].into(),
                conversion: None,
            },
            Effect::Spend {
                from: vec![tissue.clone()],
                to: Binding::Place,
                amount: rule.fee.into(),
                into: Some(SOIL.into()),
            },
        ],
    );
    consume.requires.extend([
        lineage_actor(line),
        Query::Account { who: Binding::Actor, key: IN_PASSAGE.into(), at_least: rule.sugar },
    ]);
    if rule.fee > rule.sugar {
        consume.requires.push(Query::Account { who: Binding::Actor, key: tissue, at_least: rule.fee - rule.sugar });
    }
    consume.period = Some(every);
    consume.priority = 2;
    consume
}
