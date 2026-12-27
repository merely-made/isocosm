use super::*;

impl Mood {
    fn low_between(&self, a: u64, b: u64, motive: i64) -> bool {
        let (lo, hi) = (a.min(b), a.max(b));
        self.at(lo) < motive || self.below.iter().any(|(below, _)| lo < *below && *below <= hi && self.at(*below) < motive)
    }
}

fn tied(n: u64, ways: u64, k: u64, key: u64) -> u64 {
    n / ways + u64::from((k + ways - key % ways) % ways < n % ways)
}

const SINGLY: u64 = 64;

impl Way {
    fn due(&self, t: Tick, born: Tick) -> bool {
        self.every <= 1 || (t > born && (t - born).is_multiple_of(self.every))
    }
}

fn favoured<'a>(ways: impl Iterator<Item = &'a Way>, knows: &[(Key, i64)]) -> Vec<&'a Way> {
    let known = |w: &Way| knows.iter().find(|(name, _)| *name == w.name).map_or(0, |(_, weight)| *weight);
    let mut ways: Vec<&Way> = ways.collect();
    if !knows.is_empty() && let Some(best) = ways.iter().map(|w| known(w)).max() {
        ways.retain(|w| known(w) == best);
    }
    ways
}

fn tie(ways: &[&Way]) -> u64 {
    let names: Vec<&Key> = ways.iter().map(|w| &w.name).collect();
    u64::from_str_radix(&crate::digest(&names)[..16], 16).unwrap_or(0)
}

impl Place<'_> {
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

    fn holds_at(&self, b: &Biology, r: &Row, was: u64, ends: u64, t: Tick) -> u64 {
        let paid = |until: Tick| i128::from(firings(r.from, until, r.born, b.upkeep_period).saturating_mul(b.upkeep));
        let rest = i128::from(ends) + paid(self.now) - i128::from(was);
        let even = rest * i128::from(t - r.from) / i128::from((self.now - r.from).max(1));
        u64::try_from(i128::from(was) + even - paid(t)).unwrap_or(0)
    }

    fn crossing(&self, b: &Biology, r: &Row, motive: i64, table: Option<(u64, u64)>) -> Vec<(Id, u64)> {
        let pace = b.decides.max(1);
        let was = r.was.1 / r.was.0.max(1);
        let (holds, over) = (r.matter / r.count, r.matter % r.count);
        let upkeep = firings(r.from, self.now, r.born, b.upkeep_period).saturating_mul(b.upkeep);
        let seeded = self.rules.directing_ref().movement_ties == crate::rules::MovementTies::Seeded;
        let mut out: Vec<(Id, u64)> = Vec::new();
        for (lo, hi, ends) in [(0, over, holds + 1), (over, r.count, holds)] {
            if lo == hi || !r.mood.low_between(was.min(ends).saturating_sub(upkeep), was.max(ends), motive) {
                continue;
            }
            for class in 0..(hi - lo).min(pace) {
                let (mut members, mut gone) = ((hi - lo - class - 1) / pace + 1, 0u64);
                let id = r.first + lo + class;
                let mut t = r.from + 1 + (pace - (r.from + 1 + id) % pace) % pace;
                while t <= self.now && members > 0 {
                    let due = favoured(self.ways.iter().filter(|w| w.due(t, r.born)), &r.knows);
                    if !due.is_empty() && r.mood.at(self.holds_at(b, r, was, ends, t)) < motive {
                        let key = self.draw(b, 31, id ^ t.rotate_left(24));
                        let go = table.map_or(members, |(unfed, turns)| fraction(members, unfed, turns, key ^ 1).min(members));
                        let ways = due.len() as u64;
                        let mut send = |to: Id, n: u64| match out.iter_mut().find(|(at, _)| *at == to) {
                            _ if n == 0 => {},
                            Some(slot) => slot.1 += n,
                            None => out.push((to, n)),
                        };
                        let mut left = go;
                        if seeded && let Some(roads) = &r.movement {
                            let steps = roads.open(due.iter().map(|w| w.name.as_str()));
                            let settings = self.rules.directing_ref().movement.clone().unwrap_or_default();
                            for (to, n) in roads.sample(&steps, &settings, self.seed, id + gone * pace, pace, go, t, key) {
                                match to {
                                    crate::directing::movement::To::Road { site, .. } => send(site, n),
                                    _ => left -= n,
                                }
                            }
                        } else if ways == 1 || !seeded {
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
                        (members, gone) = (members - left, gone + left);
                    }
                    t += pace;
                }
            }
        }
        out
    }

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
