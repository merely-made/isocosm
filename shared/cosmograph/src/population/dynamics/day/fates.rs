use super::*;

impl Place<'_> {
    /// Losses, meals, upkeep, starvation, age, waking and births for one kind's rows.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fates(
        &self,
        at: &[Form],
        i: usize,
        rows: &mut [Row],
        ground: &mut Ground,
        room: &mut u64,
        standing: &mut BTreeMap<Key, u64>,
        tally: &mut Tally,
    ) {
        let f = at[i];
        let b = &self.plan.forms[f.form];
        let dung = self.dung(&f, b);
        ground.dung += dung;
        let mut eaten = f.food - dung;
        for r in &mut rows[f.start..f.dormant] {
            let key = self.draw(b, 41, r.first);
            eaten -= r.meal;
            // A row may give a partner more than it opened the window with, out of what it gained.
            let mut m = r.matter + r.gain + r.meal - r.lost;
            (r.gain, r.lost) = (0, 0);
            let over = m.saturating_sub(r.limit());
            ground.soil[0] += over;
            m -= over;
            let mut alive = r.count.min(m);
            let due = alive.saturating_mul(self.clock(r, b.upkeep_period)).saturating_mul(b.upkeep).min(m);
            m -= due;
            ground.soil[0] += due;
            alive = alive.min(m);
            tally.starved += r.count - alive;
            let age = self.now.saturating_sub(r.born);
            let old = if b.lifespan > 0 && age >= b.lifespan {
                alive
            } else if let Some(aging) = b.aging {
                aging.per_year(age).map_or(0, |rate| {
                    fraction(alive, rate.saturating_mul(self.now - r.from), aging.year.max(1).saturating_mul(1_000_000), key ^ 1)
                })
            } else if b.hazard > 0 && age >= b.hazard_start {
                reached(alive, b.hazard, self.clock(r, b.hazard_period), key ^ 1)
            } else {
                0
            }
            .min(alive);
            let mut left_behind = share(m, old, alive);
            alive -= old;
            m -= left_behind;
            let mut here = standing.get(&b.lineage).copied().unwrap_or(0).saturating_sub(r.count - alive);
            standing.insert(b.lineage.clone(), here);
            if b.child > 0 && age >= b.maturity && alive > 0 {
                let parents = holding(alive, m, b.gate);
                // The ceiling is read as each firing begins: every parent bears together until it closes.
                let open = Self::headroom(&b.breeds_below, standing).div_ceil(parents.max(1));
                let firings = self.clock(r, b.birth_period).min(open);
                // A parent bears again only while it still holds the gate, and every member keeps a unit.
                let again = parents.saturating_add(m.saturating_sub(alive.saturating_mul(b.gate.max(1))) / b.child);
                let mut young = parents.saturating_mul(firings).min(again).min((m - alive) / b.child).min(*room);
                if b.semelparous {
                    young = young.min(alive);
                    let spent = share(m, young, alive).max(young * b.child);
                    left_behind += spent - young * b.child;
                    m -= spent - young * b.child;
                    alive -= young;
                }
                m -= young * b.child;
                r.young = young;
                *room -= young;
                tally.births += young;
                let sown = self.scatter(b, r, key ^ 3);
                tally.sown += sown;
                here = here.saturating_sub(if b.semelparous { young } else { 0 });
                if !b.seed {
                    here += young - sown;
                }
                standing.insert(b.lineage.clone(), here);
            }
            r.dead = r.count - alive;
            r.dead_matter = left_behind;
            tally.deaths += r.dead;
            (r.count, r.matter) = (alive, m);
        }
        ground.soil[0] += eaten;
        for r in &mut rows[f.dormant..f.dead] {
            let key = self.draw(b, 42, r.first);
            let due = r.count.saturating_mul(self.clock(r, b.resting_period)).saturating_mul(b.upkeep).min(r.matter);
            let mut m = r.matter - due;
            ground.soil[0] += due;
            let mut alive = r.count.min(m);
            let open = Self::headroom(&b.wakes_below, standing);
            if (self.habitable || !b.needs_habitable[2]) && b.wake_period > 0 && open > 0 {
                // The crowding gate is read as each firing begins; one firing may carry the place past it.
                let firings = self.clock(r, b.wake_period);
                let mut woke = reached(alive, b.wake, firings, key ^ 2);
                if firings > 1 && woke > open {
                    woke = open.max(reached(alive, b.wake, 1, key ^ 2));
                }
                *standing.entry(b.lineage.clone()).or_default() += woke;
                r.woke = woke;
                r.woke_matter = share(m, woke, alive);
                alive -= woke;
                m -= r.woke_matter;
                tally.woke += woke;
            }
            r.dead = r.count - alive - r.woke;
            tally.deaths += r.dead;
            (r.count, r.matter) = (alive, m);
        }
        let (mut taken, mut carrion) = (f.gone.paid, f.carrion);
        for r in &mut rows[f.dead..f.end] {
            let removed = share(taken, r.matter, carrion).min(r.matter);
            carrion -= r.matter;
            taken -= removed;
            r.matter -= removed;
            r.husk = r.matter == 0;
        }
        debug_assert_eq!(taken, 0, "more carrion was eaten than lay there");
    }
}
