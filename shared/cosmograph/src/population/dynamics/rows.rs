use super::*;
use crate::genome::{Genome, Lived, Vitals};

#[derive(Clone, Debug)]
pub(super) struct Row {
    pub first: Id,
    pub count: u64,
    pub form: usize,
    pub life: Life,
    pub born: Tick,
    pub from: Tick,
    pub held: u64,
    pub room: u64,
    pub bite: [u64; 2],
    pub lit: Option<Arc<Canopy>>,
    pub mood: Mood,
    pub knows: Vec<(Key, i64)>,
    pub movement: Option<crate::directing::movement::Roads>,
    pub turns: u64,
    pub meal: u64,
    pub matter: u64,
    pub pinned: bool,
    pub gain: u64,
    pub lost: u64,
    pub dead: u64,
    pub dead_matter: u64,
    pub woke: u64,
    pub woke_matter: u64,
    pub left: Vec<(Id, u64, u64)>,
    pub young: u64,
    pub sown: Vec<(Id, u64)>,
    pub husk: bool,
    pub was: (u64, u64),
    pub vitals: Option<Box<Vitals>>,
    pub genome: Option<Arc<Genome>>,
    pub lived: Lived,
}

impl Row {
    pub(super) fn limit(&self) -> u64 {
        self.count.saturating_mul(self.held.saturating_add(self.room))
    }

    pub(super) fn bitten(&self) -> u64 {
        if self.count == 0 || self.matter == 0 {
            return 0;
        }
        let each = u128::from(self.matter) * 1000 / u128::from(self.count);
        let [part, of] = self.bite;
        u64::try_from(each * u128::from(part) / u128::from(of.max(1))).unwrap_or(u64::MAX).max(1000)
    }

    pub(super) fn holding(&self, threshold: u64) -> u64 {
        holding(self.count, self.matter, threshold)
    }

    #[cfg(test)]
    pub(super) fn gone(&self) -> (u64, u64) {
        self.left.iter().fold((0, 0), |(n, m), (_, members, matter)| (n + members, m + matter))
    }

    pub(super) fn changed(&self) -> bool {
        (self.count, self.matter) != self.was || self.dead + self.woke + self.young > 0 || !self.left.is_empty() || self.husk || self.lived.sleeps
    }
}

pub(super) fn holding(count: u64, matter: u64, threshold: u64) -> u64 {
    if threshold == 0 {
        return count;
    }
    matter.saturating_sub(count.saturating_mul(threshold - 1)).min(count)
}

pub(super) fn residents(sim: &Simulation) -> BTreeMap<Id, Vec<Id>> {
    let mut at: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for (&first, g) in &sim.state.population.groups {
        if let Some(site) = g.entity.resident_site() {
            at.entry(site).or_default().push(first);
        }
    }
    at
}

fn roads(sim: &Simulation, plan: &Plan, group: &Cohort, life: Life) -> Vec<(Key, i64)> {
    if life != Life::Active || plan.moves.is_empty() {
        return Vec::new();
    }
    let mut known = sim.acts_known(&group.entity);
    plan.moves.iter().filter_map(|m| known.remove_entry(m.name())).filter(|(_, weight)| *weight != 0).collect()
}

pub(super) fn read(
    sim: &Simulation,
    plan: &mut Plan,
    seen: &mut HashMap<usize, Seen>,
    firsts: &[Id],
    pinned: &BTreeSet<Id>,
    from: Tick,
) -> Result<Vec<Row>> {
    let rules = &sim.genesis.rules;
    let mut rows = Vec::with_capacity(firsts.len());
    for &first in firsts {
        let group = &sim.state.population.groups[&first];
        let Some(seen) = plan.see(seen, rules, &sim.state.lineages, group)? else { continue };
        let tissue = &plan.forms[seen.form].tissue;
        let pooled = group.pool.get(tissue).copied().unwrap_or(0);
        let total = i128::from(group.count) * i128::from(seen.held) + pooled;
        let matter = u64::try_from(total).map_err(|_| format!("cohort {first} holds no whole tissue"))?;
        let genome = sim.genome_of(first, &group.entity).filter(|_| rules.genome.is_some()).cloned();
        let vitals = genome.as_ref().map(|_| group.vitals.clone().unwrap_or_default());
        rows.push(Row {
            first,
            count: group.count,
            form: seen.form,
            life: seen.life,
            born: group.entity.born,
            from: from.max(group.entity.arrived).min(sim.biological_tick()),
            held: seen.held,
            room: seen.room,
            bite: seen.bite,
            lit: seen.lit,
            mood: seen.mood,
            knows: roads(sim, plan, group, seen.life),
            movement: sim.movement_roads(first),
            turns: 0,
            meal: 0,
            matter,
            pinned: group.entity.authored.is_some() || pinned.range(first..first.saturating_add(group.count)).next().is_some(),
            gain: 0,
            lost: 0,
            dead: 0,
            dead_matter: 0,
            woke: 0,
            woke_matter: 0,
            left: Vec::new(),
            young: 0,
            sown: Vec::new(),
            husk: false,
            was: (group.count, matter),
            vitals,
            genome,
            lived: Lived::default(),
        });
    }
    let mut lead: BTreeMap<usize, Id> = BTreeMap::new();
    for r in &rows {
        let first = lead.entry(r.form).or_insert(r.first);
        *first = (*first).min(r.first);
    }
    rows.sort_by_key(|r| (plan.forms[r.form].line, lead[&r.form], r.life, r.born, r.first));
    Ok(rows)
}
