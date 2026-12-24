use super::*;

impl Mood {
    /// Whether the mood falls below `motive` anywhere between two holdings.
    fn low_between(&self, a: u64, b: u64, motive: i64) -> bool {
        let (lo, hi) = (a.min(b), a.max(b));
        self.at(lo) < motive || self.below.iter().any(|(below, _)| lo < *below && *below <= hi && self.at(*below) < motive)
    }
}

/// `n` shared over `ways` ties: evenly, the odd ones from the tie the draw names.
fn tied(n: u64, ways: u64, k: u64, key: u64) -> u64 {
    n / ways + u64::from((k + ways - key % ways) % ways < n % ways)
}

/// The most leavers on one turn that each draw their own road; more than these are shared evenly.
const SINGLY: u64 = 64;

impl Way {
    fn due(&self, t: Tick, born: Tick) -> bool {
        self.every <= 1 || (t > born && (t - born).is_multiple_of(self.every))
    }
}

/// The scheduler's key for a set of tied moves, as its own tie draw names them.
fn tie(ways: &[&Way]) -> u64 {
    let names: Vec<&Key> = ways.iter().map(|w| &w.name).collect();
    u64::from_str_radix(&crate::digest(&names)[..16], 16).unwrap_or(0)
}

impl Place<'_> {
    /// The rules' moves, taken as the minute scheduler offers them. A member decides on the
    /// ticks its identity and its line's pace name. It may cross while its mood is below the
    /// moves' motive, by a move that is due at its age, and an eater only on a turn that found
    /// no food. Moves that are due together tie, and the tie is the scheduler's own draw, by
    /// member and tick, so a member alone takes the road it would have by the minute. A member
    /// crosses once in a window and arrives with what it holds.
    pub(super) fn leaving(&self, at: &[Form], rows: &mut [Row], tally: &mut Tally) {
        let Some(motive) = self.plan.motive else { return };
        if self.ways.is_empty() {
            return;
        }
        for f in at {
            let b = &self.plan.forms[f.form];
            let eats = b.meal > 0 && b.feed_period > 0;
            for r in &mut rows[f.start..f.dormant] {
                if r.count == 0 || self.now <= r.from {
                    continue;
                }
                // A hungry eater takes the road only on the turns its bite found nothing.
                let table = (eats && r.turns > 0 && f.turns > 0).then_some((f.unfed, f.turns));
                for (to, members) in self.crossing(b, r, motive, table) {
                    let matter = share(r.matter, members, r.count);
                    r.left.push((to, members, matter));
                    r.count -= members;
                    r.matter -= matter;
                    tally.moved += members;
                }
            }
        }
    }

    /// What a member holds at tick `t`, between what it opened the window with and what it
    /// ends with. Upkeep falls on its own clock, as the scheduler takes it, and the rest of the
    /// window's change is spread evenly.
    fn holds_at(&self, b: &Biology, r: &Row, was: u64, ends: u64, t: Tick) -> u64 {
        let paid = |until: Tick| i128::from(firings(r.from, until, r.born, b.upkeep_period).saturating_mul(b.upkeep));
        let rest = i128::from(ends) + paid(self.now) - i128::from(was);
        let even = rest * i128::from(t - r.from) / i128::from((self.now - r.from).max(1));
        u64::try_from(i128::from(was) + even - paid(t)).unwrap_or(0)
    }

    /// The members of a row that cross in the window, by the place each goes to.
    fn crossing(&self, b: &Biology, r: &Row, motive: i64, table: Option<(u64, u64)>) -> Vec<(Id, u64)> {
        let pace = b.decides.max(1);
        let was = r.was.1 / r.was.0.max(1);
        let (holds, over) = (r.matter / r.count, r.matter % r.count);
        let upkeep = firings(r.from, self.now, r.born, b.upkeep_period).saturating_mul(b.upkeep);
        let seeded = self.rules.directing_ref().movement_ties == crate::rules::MovementTies::Seeded;
        let mut out: Vec<(Id, u64)> = Vec::new();
        // The tissue is spread evenly: the first `over` members hold one unit more than the rest.
        for (lo, hi, ends) in [(0, over, holds + 1), (over, r.count, holds)] {
            // Upkeep may take a member below both ends before the rest of its day makes it up.
            if lo == hi || !r.mood.low_between(was.min(ends).saturating_sub(upkeep), was.max(ends), motive) {
                continue;
            }
            // Members a pace apart in identity decide on the same ticks.
            for class in 0..(hi - lo).min(pace) {
                let (mut members, mut gone) = ((hi - lo - class - 1) / pace + 1, 0u64);
                let id = r.first + lo + class;
                let mut t = r.from + 1 + (pace - (r.from + 1 + id) % pace) % pace;
                while t <= self.now && members > 0 {
                    let due: Vec<&Way> = self.ways.iter().filter(|w| w.due(t, r.born)).collect();
                    if !due.is_empty() && r.mood.at(self.holds_at(b, r, was, ends, t)) < motive {
                        let key = self.draw(b, 31, id ^ t.rotate_left(24));
                        let go = table.map_or(members, |(unfed, turns)| fraction(members, unfed, turns, key ^ 1).min(members));
                        let ways = due.len() as u64;
                        let mut send = |to: Id, n: u64| match out.iter_mut().find(|(at, _)| *at == to) {
                            _ if n == 0 => {},
                            Some(slot) => slot.1 += n,
                            None => out.push((to, n)),
                        };
                        if ways == 1 || !seeded {
                            // Without a seeded tie the scheduler takes the first move it weighed.
                            send(due[0].to, go);
                        } else if go <= SINGLY {
                            let set = tie(&due);
                            for k in gone..gone + go {
                                let road = crate::draw(self.seed, "directing:movement-tie", &[id + k * pace, t, set]) % ways;
                                send(due[road as usize].to, 1);
                            }
                        } else {
                            for (k, way) in due.iter().enumerate() {
                                send(way.to, tied(go, ways, k as u64, key));
                            }
                        }
                        (members, gone) = (members - go, gone + go);
                    }
                    t += pace;
                }
            }
        }
        out
    }

    /// The young of a row its birth scatters next door: the place's medium is the chance in a
    /// hundred, and the routes tie.
    pub(super) fn scatter(&self, b: &Biology, r: &mut Row, key: u64) -> u64 {
        let Some(medium) = b.scatter.as_ref().filter(|_| !self.routes.is_empty() && r.young > 0) else { return 0 };
        let chance = self.conditions.get(medium).map_or(0, |v| (*v).clamp(0, 100) as u64);
        let sown = fraction(r.young, chance, 100, key).min(r.young);
        let ways = self.routes.len() as u64;
        for (k, route) in self.routes.iter().enumerate() {
            let n = tied(sown, ways, k as u64, mix(key));
            match r.sown.iter_mut().find(|(to, _)| *to == route.to) {
                _ if n == 0 => {},
                Some(slot) => slot.1 += n,
                None => r.sown.push((route.to, n)),
            }
        }
        sown
    }
}
