use super::{rows::{Row, holding}, *};

mod crossing;
mod fates;
mod growth;
mod meals;

/// One settled place across one day: a cell stepped from its own state.
pub(super) struct Place<'a> {
    pub plan: &'a Plan,
    pub rules: &'a Rules,
    pub daily: Daily,
    pub key: u64,
    /// The window settled: the ticks after `from` up to `now`.
    pub from: Tick,
    pub now: Tick,
    pub habitable: bool,
    pub conditions: &'a BTreeMap<Key, i64>,
    pub routes: &'a [crate::schema::Route],
    /// The ways out the rules' moves open here, in the order the scheduler weighs them.
    pub ways: &'a [Way],
    /// The world's seed for the draws the scheduler would make itself.
    pub seed: u64,
    pub credit: u64,
}

/// A way out of a place: the move that takes it, where it leads, and the ticks of a member's
/// age between the turns it comes due.
pub(super) struct Way {
    pub name: Key,
    pub to: Id,
    pub every: Tick,
}

#[derive(Default, Clone, Copy)]
struct Form {
    form: usize,
    start: usize,
    dormant: usize,
    dead: usize,
    end: usize,
    members: u64,
    supply: u64,
    reach: u64,
    carrion: u64,
    /// What one bite takes of the living and of the dead, in thousandths of a unit.
    bite: [u64; 2],
    /// Bites its members take in the window, and those that found nothing.
    turns: u64,
    unfed: u64,
    food: u64,
    live: Claims,
    gone: Claims,
}

fn forms(rows: &[Row]) -> Vec<Form> {
    let mut out: Vec<Form> = Vec::new();
    // A bite lands on a body in proportion to what it holds, so a kind's bite weighs each row's by its tissue.
    let mut bites: Vec<[u128; 2]> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        if out.last().is_none_or(|f| f.form != r.form) {
            out.push(Form { form: r.form, start: i, dormant: i, dead: i, end: i, ..Form::default() });
            bites.push([0, 0]);
        }
        let (f, bite) = (out.last_mut().expect("pushed above"), bites.last_mut().expect("pushed above"));
        f.end = i + 1;
        match r.life {
            Life::Active => {
                f.dormant = i + 1;
                f.dead = i + 1;
                f.members += r.count;
                f.supply += r.matter;
                bite[0] += u128::from(r.matter) * u128::from(r.bitten());
            },
            Life::Dormant => f.dead = i + 1,
            Life::Dead => {
                f.carrion += r.matter;
                bite[1] += u128::from(r.matter) * u128::from(r.bitten());
            },
        }
    }
    for (f, bite) in out.iter_mut().zip(bites) {
        f.bite = [wide(bite[0] / u128::from(f.supply.max(1))), wide(bite[1] / u128::from(f.carrion.max(1)))];
    }
    out
}

fn wide(n: u128) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

impl Ground {
    fn take(&mut self, axis: usize, amount: u64) {
        self.soil[axis] -= amount;
        if axis > 0 {
            self.owed[axis] = self.owed[axis].saturating_add(amount);
        }
    }

    fn can_fix(&self, b: &Uptake, mut turns: u64) -> u64 {
        if let Some(lit) = self.light.checked_div(b.light) {
            turns = turns.min(lit);
        }
        for (i, &amount) in b.cost.iter().enumerate() {
            if let Some(fed) = self.soil[i].checked_div(amount) {
                turns = turns.min(fed);
            }
        }
        turns
    }

    fn fix(&mut self, b: &Uptake, requested: u64) -> u64 {
        let turns = self.can_fix(b, requested);
        self.light -= turns * b.light;
        for (i, &amount) in b.cost.iter().enumerate() {
            self.take(i, turns * amount);
        }
        turns
    }
}

/// Firings of a process on a body's own clock in the ticks after `from` up to `now`: every
/// `every` ticks after `born`, the ticks the minute scheduler would have called it.
pub(super) fn firings(from: Tick, now: Tick, born: Tick, every: Tick) -> u64 {
    match every {
        0 => 0,
        1 => now.saturating_sub(from),
        _ if now <= born || now <= from => 0,
        _ => (now - born) / every - (from.max(born) - born) / every,
    }
}

impl Place<'_> {
    /// How many more active members a gate admits before it closes; boundless without one.
    fn headroom(gate: &Option<Crowd>, standing: &BTreeMap<Key, u64>) -> u64 {
        gate.as_ref().map_or(u64::MAX, |g| {
            g.amount.saturating_sub(g.among.iter().filter_map(|line| standing.get(line)).sum::<u64>())
        })
    }

    fn draw(&self, b: &Biology, tag: u64, of: u64) -> u64 {
        mix(self.key ^ mix(b.line.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ tag.wrapping_mul(0xff51_afd7_ed55_8ccd) ^ of.rotate_left(32)))
    }

    /// Firings in the window of a process on the world's clock: every tick that divides by `every`.
    pub(super) fn fired(&self, every: Tick) -> u64 {
        if every == 0 {
            return 0;
        }
        self.now / every - self.from.min(self.now) / every
    }

    /// Firings of a process on a row's own clock since the row last stood stepped.
    fn clock(&self, r: &Row, every: Tick) -> u64 {
        firings(r.from, self.now, r.born, every)
    }

    /// Fixing turns a row takes in the window. A member fixes on the turns its lit canopy is
    /// due, as the scheduler counts them: `lit` of every `full` turns, by the turn's own number.
    /// Its canopy is read at the tissue it holds as the window opens.
    pub(super) fn fixing(&self, u: &Uptake, every: Tick, r: &Row) -> u64 {
        if every == 0 || r.count == 0 || self.now <= r.from {
            return 0;
        }
        // The turns its clock fires on in the window, numbered as the scheduler numbers them.
        let (first, last) = if every == 1 {
            (r.from + 1, self.now)
        } else if self.now <= r.born {
            return 0;
        } else {
            let behind = r.born / every;
            ((r.from.max(r.born) - r.born) / every + 1 + behind, (self.now - r.born) / every + behind)
        };
        if last < first {
            return 0;
        }
        let full = u.fixing.1.max(1);
        let due = |lit: u64, upto: u64| {
            let rate = u128::from(lit.min(full));
            wide(u128::from(upto / full) * rate + u128::from(upto % full) * rate / u128::from(full))
        };
        // The tissue is spread evenly: `over` members hold one unit more than the rest.
        let (holds, over) = (r.matter / r.count, r.matter % r.count);
        let mut acts = 0u64;
        for (holds, members) in [(holds, r.count - over), (holds + 1, over)] {
            if members == 0 || holds == 0 {
                continue;
            }
            // Without a curve of its own the row fixes at its kind's rate.
            let lit = match (u.canopy, &r.lit) {
                (Some(_), Some(curve)) => curve.at(self.rules, holds),
                _ => u.fixing.0,
            };
            acts = acts.saturating_add(members.saturating_mul(due(lit, last + 1) - due(lit, first)));
        }
        acts
    }

    /// Growth acts a row takes in the window, each member followed through it by its own clock.
    /// Growth turns, the scarce draw of `draws` a turn and upkeep fall in the order the
    /// scheduler brings them, growth first on a shared tick; what the row eats and what it
    /// loses to eaters are spread evenly across the window. A turn reads the canopy at what the
    /// member holds then, and a member that holds nothing has died and grows no more.
    pub(super) fn grows(&self, b: &Biology, r: &Row, draws: u64) -> u64 {
        let (u, every) = (&b.production, b.production_period);
        let span = self.now.saturating_sub(r.from);
        let drawn = if draws > 0 { b.tuned } else { 0 };
        let events = [every, b.upkeep_period, drawn].iter().fold(0u64, |n, p| n.saturating_add(firings(r.from, self.now, r.born, *p)));
        // Without a curve, or on a clock too fast to follow turn by turn, the canopy as the window opens.
        let followed = u.canopy.is_some() && every > 1 && events <= 256 && r.count > 0 && span > 0;
        let Some(curve) = r.lit.as_ref().filter(|_| followed) else { return self.fixing(u, every, r) };
        let unit: u64 = u.cost.iter().sum();
        let (full, top) = (u128::from(u.fixing.1.max(1)), r.held.saturating_add(r.room));
        let (lost, fed) = (u128::from(r.lost) * 1000 / u128::from(r.count), u128::from(r.meal) * 1000 / u128::from(r.count));
        let after = r.from.max(r.born);
        let next = |period: Tick| match period {
            0 => Tick::MAX,
            _ => r.born.saturating_add(((after - r.born) / period + 1).saturating_mul(period)),
        };
        let (holds, over) = (r.matter / r.count, r.matter % r.count);
        let mut acts = 0u64;
        for (holds, members) in [(holds, r.count - over), (holds + 1, over)] {
            if members == 0 || holds == 0 {
                continue;
            }
            let (mut grow_at, mut pay_at, mut draw_at) = (next(every), next(b.upkeep_period), next(drawn));
            let (mut grown, mut paid, mut mine) = (0u64, 0u64, 0u64);
            while grow_at.min(pay_at).min(draw_at) <= self.now {
                let t = grow_at.min(pay_at).min(draw_at);
                let so_far = |all: u128| wide(all * u128::from(t - r.from) / u128::from(span) / 1000);
                let level = (holds + grown).saturating_add(so_far(fed)).saturating_sub(paid.saturating_add(so_far(lost)));
                if level == 0 {
                    break;
                }
                if grow_at == t {
                    let rate = u128::from(curve.at(self.rules, level)).min(full);
                    let phase = u128::from(t / every) % full;
                    if (phase + 1) * rate / full != phase * rate / full && level.saturating_add(unit) <= top {
                        (grown, mine) = (grown + unit, mine + 1);
                    }
                    grow_at = grow_at.saturating_add(every);
                } else if draw_at == t {
                    if level.saturating_add(draws) <= top {
                        grown += draws;
                    }
                    draw_at = draw_at.saturating_add(drawn);
                } else {
                    paid = paid.saturating_add(b.upkeep.min(level));
                    pay_at = pay_at.saturating_add(b.upkeep_period);
                }
            }
            acts = acts.saturating_add(members.saturating_mul(mine));
        }
        acts
    }

    pub(super) fn settle(&self, ground: &mut Ground, rows: &mut [Row], room: &mut u64, tally: &mut Tally) -> Result<()> {
        let before = ground.light;
        ground.light = ground.light.saturating_add(self.credit);
        let mut at = forms(rows);
        tally.groups += rows.len() as u64;
        self.meals(&mut at, rows, tally)?;
        self.losses(&at, rows);
        self.served(&at, rows);
        self.growth(&mut at, rows, ground, tally);
        // Active members of each line here, as the gates on breeding and waking count them.
        let mut standing: BTreeMap<Key, u64> = BTreeMap::new();
        for f in at.iter().filter(|f| f.members > 0) {
            *standing.entry(self.plan.forms[f.form].lineage.clone()).or_default() += f.members;
        }
        for i in 0..at.len() {
            self.fates(&at, i, rows, ground, room, &mut standing, tally);
        }
        self.rotting(&at, rows, ground, tally);
        self.leaving(&at, rows, tally);
        if let Some((every, amount)) = self.plan.dung_rot {
            let rot = ground.dung.min(self.fired(every).saturating_mul(amount));
            ground.dung -= rot;
            ground.soil[0] += rot;
            tally.recycled += rot;
        }
        for &(axis, chunk, every) in &self.plan.sorts {
            let moved = self.fired(every).saturating_mul(chunk).min(ground.owed[axis]).min(ground.soil[0]);
            let moved = moved - moved % chunk.max(1);
            ground.soil[0] -= moved;
            ground.owed[axis] -= moved;
            ground.soil[axis] += moved;
        }
        ground.light = ground.light.min(self.plan.light_limit.max(before));
        Ok(())
    }

    /// What was eaten of each kind comes off its rows in proportion to what they hold.
    fn losses(&self, at: &[Form], rows: &mut [Row]) {
        for f in at {
            let (mut loss, mut supply) = (f.live.paid, f.supply);
            for r in &mut rows[f.start..f.dormant] {
                r.lost = share(loss, r.matter, supply).min(r.matter);
                supply -= r.matter;
                loss -= r.lost;
            }
            debug_assert_eq!(loss, 0, "a kind lost more than it held");
        }
    }

    /// The dung a kind leaves of what it ate this window.
    fn dung(&self, f: &Form, b: &Biology) -> u64 {
        match (b.leaves_dung, self.rules.detritus.as_ref()) {
            (true, Some(rule)) => rule.dung(f.food, self.draw(b, 40, 0)).min(f.food),
            _ => 0,
        }
    }

    /// What each row eats of its kind's food, by the bites it took.
    fn served(&self, at: &[Form], rows: &mut [Row]) {
        for f in at {
            let mut eaten = f.food - self.dung(f, &self.plan.forms[f.form]);
            let by_turns = f.turns > 0;
            let mut mouths = if by_turns { f.turns } else { f.members };
            for r in &mut rows[f.start..f.dormant] {
                let weight = if by_turns { r.turns } else { r.count };
                r.meal = share(eaten, weight, mouths);
                mouths -= weight;
                eaten -= r.meal;
            }
        }
    }

    /// The ground rots the dead of each kind: each firing takes the rule's share of one body, at least a unit.
    fn rotting(&self, at: &[Form], rows: &mut [Row], ground: &mut Ground, tally: &mut Tally) {
        let [n, d] = self.plan.rot;
        let per = wide(u128::from(n) * 1_000_000 / u128::from(d.max(1)));
        let mut i = 0;
        while i < at.len() {
            let b = &self.plan.forms[at[i].form];
            let mut j = i;
            let mut bodies = 0u64;
            while j < at.len() && self.plan.forms[at[j].form].line == b.line {
                let f = &at[j];
                if self.plan.forms[f.form].rot > 0 {
                    bodies += rows[f.dead..f.end].iter().filter(|r| r.matter > 0).map(|r| r.count).sum::<u64>();
                }
                j += 1;
            }
            for f in &at[i..j] {
                let rot = self.plan.forms[f.form].rot;
                let firings = if rot > 0 { self.fired(rot) } else { 0 };
                for r in &mut rows[f.dead..f.end] {
                    let mine = fraction(firings, r.count, bodies, self.draw(b, 43, r.first));
                    let gone = if r.matter == 0 || mine == 0 {
                        0
                    } else if mine >= r.count {
                        reached(r.matter, per, mine / r.count, self.draw(b, 44, r.first)).max(mine.min(r.matter))
                    } else {
                        wide(u128::from(share(r.matter, mine, r.count)) * u128::from(n) / u128::from(d.max(1))).max(mine).min(r.matter)
                    };
                    r.matter -= gone;
                    ground.soil[0] += gone;
                    tally.recycled += gone;
                    r.husk = r.matter == 0;
                }
            }
            i = j;
        }
    }
}
