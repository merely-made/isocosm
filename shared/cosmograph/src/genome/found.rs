use super::{Genetics, Genome, Vitals, minute::{KEEP, SHED, SLEEP, WOUND}, sheet::Draft};
use crate::{
    Founding, Result,
    generate::process,
    rules::{Amount, Binding, Causation, Effect, Query, Rules},
    schema::{Key, Lineage},
    simulation::Genesis,
};
use std::{collections::BTreeSet, sync::Arc};

const BASE: [&str; 5] = ["need:hunger", "need:wound", "process:ecology:birth", "process:move:side", "process:body:rest"];
const GLAND: &str = "body:gland";
const SECRETE: &str = "function:secrete";
const CYCLE: &str = "ability:cycle";
const SLOT: u8 = 249;

fn kinds(line: &Lineage) -> BTreeSet<&Key> {
    let Some(development) = &line.development else { return BTreeSet::new() };
    development
        .recipe
        .tagmata
        .iter()
        .flat_map(|t| std::iter::once(&t.segment).chain(&t.bears).chain(t.chain.iter().map(|link| &link.kind)))
        .collect()
}

fn line(rules: &Rules, g: &Genetics, seed: u64, key: &str, line: &Lineage) -> Result<Genome> {
    let mut draft = Draft::new(g, seed, key);
    for base in BASE {
        draft.add(base)?;
    }
    for gene in &line.traits {
        draft.add(if gene.starts_with(CYCLE) { CYCLE } else { gene })?;
    }
    let catalog = crate::catalog::catalog();
    for kind in kinds(line) {
        let lowered = rules.repertoire.as_ref().and_then(|l| l.kinds.get(kind));
        match lowered.and_then(|entry| catalog.part_by_key(&entry.part)) {
            Some(part) => {
                for entry in part.traits.iter().chain(part.effects.values().flatten()) {
                    draft.add(entry)?;
                }
            },
            None if rules.kinds.get(kind).is_some_and(|t| t.cells.get(SECRETE).copied().unwrap_or(0) > 0) => draft.add(GLAND)?,
            None => {},
        }
    }
    let genome = draft.done();
    genome.validate(g).map_err(|e| format!("{key}: {e}"))?;
    Ok(genome)
}

fn processes(g: &mut Genesis, wound: u32) -> Result<()> {
    let mut made = vec![process(
        WOUND,
        Causation::Transition,
        vec![Effect::Wound { who: Binding::Actor, cells: Amount::Fixed(u64::from(wound)), slot: SLOT }],
    )];
    made.push(process(
        SHED,
        Causation::Transition,
        vec![Effect::Wound { who: Binding::Actor, cells: Amount::Fixed(1), slot: SLOT }],
    ));
    if let Some(dormancy) = &g.rules.dormancy {
        made.push(process(
            SLEEP,
            Causation::Transition,
            vec![Effect::Trait { who: Binding::Actor, key: dormancy.key.clone(), present: true }],
        ));
    }
    for upkeep in g.rules.processes.values() {
        let Some(n) = upkeep.id.strip_prefix("ecology:upkeep-") else { continue };
        let Some((from, into)) = upkeep.effects.iter().find_map(crate::climate::paying) else { continue };
        let spend = Effect::Spend { from, to: Binding::Place, amount: Amount::Fixed(1), into: Some(into) };
        let mut keep = process(&format!("{KEEP}{n}"), Causation::Transition, vec![spend]);
        keep.requires = upkeep.requires.iter().filter(|q| matches!(q, Query::Trait { .. })).cloned().collect();
        made.push(keep);
    }
    g.rules.limits.processes = g.rules.limits.processes.max(g.rules.processes.len() + made.len());
    g.rules.processes.extend(made.into_iter().map(|p| (p.id.clone(), p)));
    Ok(())
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(mut genetics) = founding.genome.clone() else { return Ok(()) };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("a genome is built for the bodied ecology".into());
    }
    genetics.validate()?;
    if !founding.real_time {
        genetics.step = genetics.quick;
    }
    let mut genomes = Vec::new();
    for (key, lineage) in g.lineages.iter().filter(|(_, l)| l.kingdom != "kingdom:world") {
        genomes.push((key.clone(), line(&g.rules, &genetics, g.seed, key, lineage)?));
    }
    for (key, genome) in genomes {
        g.lineages.get_mut(&key).ok_or("unknown lineage")?.genome = Some(Arc::new(genome));
    }
    processes(g, genetics.wound)?;
    for cohort in g.population.groups.values_mut() {
        if g.lineages.get(&cohort.entity.lineage).is_some_and(|l| l.genome.is_some()) {
            cohort.vitals = Some(Box::new(Vitals::default()));
        }
    }
    g.rules.genome = Some(genetics);
    Ok(())
}
