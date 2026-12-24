//! The hosted stocks of a settled place take their turns as the day reaches them: the rot,
//! entry, feeding and release the minute scheduler gives each surface, worked on cohorts. A
//! cohort divides where a stock enters only its first members, so those entered stand apart.
use super::{commit::{pool_tissue, set}, *};
use crate::{ecology::world_time::DETRITUS, lineage::offspring, meaning::matter, rules::{AccountKind, Hosting}, spread::Identity};
#[cfg(test)]
pub(super) use crate::spread::hosted_share as share;
use crate::spread::hosted_share;

const SOIL: &str = "world:soil";

/// One surface lineage, and which turns its traits take.
pub(super) struct Guest {
    pub key: Key,
    rot: bool,
    feed: bool,
    leak: bool,
    enter: bool,
}

#[cfg(test)]
impl Guest {
    pub(super) fn leaks(&self) -> bool {
        self.leak
    }
}

/// Members of one cohort that stand alike, in identity order.
struct Piece {
    origin: Id,
    /// Its members' offsets in the cohort it was cut from.
    from: u64,
    to: u64,
    alive: bool,
    /// What its members hold of each guest, together.
    stock: Vec<u64>,
    /// Its form, its tissue together and a member's own, once a turn has read its body.
    body: Option<(usize, u64, u64)>,
    changed: bool,
}

impl Piece {
    fn count(&self) -> u64 {
        self.to - self.from
    }

    /// Cuts the piece after its first `members`: they stay, and the rest is returned.
    fn cut(&mut self, members: u64) -> Self {
        let all = self.count();
        let first = |total: u64| wide(span(i128::from(total), 0, members, all));
        let stock: Vec<u64> = self.stock.iter().map(|&s| first(s)).collect();
        let rest = Self {
            origin: self.origin,
            from: self.from + members,
            to: self.to,
            alive: self.alive,
            stock: self.stock.iter().zip(&stock).map(|(all, mine)| all - mine).collect(),
            body: self.body.map(|(form, tissue, own)| (form, tissue - first(tissue), own)),
            changed: true,
        };
        self.body = self.body.map(|(form, tissue, own)| (form, first(tissue), own));
        (self.to, self.stock, self.changed) = (self.from + members, stock, true);
        rest
    }
}

fn wide(n: i128) -> u64 {
    u64::try_from(n).unwrap_or(0)
}

/// What the members from `a` up to `b` hold of a `total` lying evenly over `of` members.
pub(super) fn span(total: i128, a: u64, b: u64, of: u64) -> i128 {
    let upto = |n: u64| (total * i128::from(n)).div_euclid(i128::from(of.max(1)));
    upto(b) - upto(a)
}

/// What a cohort holds of an account: its bodies' own and its pool together.
pub(super) fn held(group: &Cohort, key: &str) -> Result<u64> {
    let own = i128::from(group.entity.accounts.get(key).copied().unwrap_or(0)) * i128::from(group.count);
    u64::try_from(own + group.pool.get(key).copied().unwrap_or(0)).map_err(|_| format!("a cohort owes {key}"))
}

/// What a cohort's stock takes of its tissue in one turn: each member's stock takes the rule's
/// share of itself and no more than the member holds. Stock and tissue lie evenly, the odd
/// units on the same members.
fn fed(count: u64, stock: u64, tissue: u64, take: [u32; 2]) -> u64 {
    let (each, more) = (stock / count, stock % count);
    let (held, odd) = (tissue / count, tissue % count);
    let both = more.min(odd);
    let of = |members: u64, stock: u64, tissue: u64| u128::from(members) * u128::from(hosted_share(stock, take).min(tissue));
    let all = of(both, each + 1, held + 1) + of(more - both, each + 1, held) + of(odd - both, each, held + 1) + of(count - more.max(odd), each, held);
    u64::try_from(all).unwrap_or(u64::MAX).min(tissue)
}

impl Simulation {
    /// The surface lineages that take turns, by key as the scheduler walks them.
    pub(super) fn guests(&self) -> Vec<Guest> {
        let Some(rule) = &self.genesis.rules.hosting else { return Vec::new() };
        // A leak gives to its host's reserve, so it takes no turn in a world that founds none.
        let reserves = self.genesis.rules.accounts.values().any(|kind| matches!(kind, AccountKind::Matter { reserve: true, .. }));
        let mut guests: Vec<Guest> = self
            .state
            .spreads
            .identities
            .iter()
            .filter_map(|identity| match identity {
                Identity::Surface(key) => Some(key),
                Identity::Territory(_) => None,
            })
            .map(|key| {
                let has = |gene: &Key| self.state.lineages.get(key).is_some_and(|l| l.traits.contains(gene));
                Guest { key: key.clone(), rot: has(&rule.rot), feed: has(&rule.feed), leak: reserves && has(&rule.leak), enter: has(&rule.enter) }
            })
            .collect();
        guests.sort_by(|a, b| a.key.cmp(&b.key));
        guests
    }

    /// The form, tissue and member's own tissue of a piece's body; none for the ground or a
    /// particular life. A body with a reserve is one the day does not read a stock against: a
    /// stock that feeds on it or leaks into that reserve sends its place back to the minute scheduler.
    fn hosted_body(&self, plan: &mut Plan, seen: &mut HashMap<usize, Seen>, p: &mut Piece) -> Result<Option<(usize, u64, u64)>> {
        if p.body.is_none() {
            let group = &self.state.population.groups[&p.origin];
            let Some(s) = plan.see(seen, &self.genesis.rules, &self.state.lineages, group)? else { return Ok(None) };
            let b = &plan.forms[s.form];
            if b.reserve {
                return Err(format!("{}: a hosted stock beside a reserve has no daily form", b.lineage));
            }
            let pooled = span(group.pool.get(&b.tissue).copied().unwrap_or(0), p.from, p.to, group.count);
            let tissue = i128::from(p.count()) * i128::from(s.held) + pooled;
            p.body = Some((s.form, u64::try_from(tissue).map_err(|_| format!("cohort {} holds no whole tissue", p.origin))?, s.held));
        }
        Ok(p.body)
    }

    /// Whether a hosted stock here has a turn to take: one in the ground that rots or enters,
    /// one in a body it feeds on or leaks into, or one the dead hold.
    pub(super) fn stirred(&self, site: Id, firsts: &[Id], guests: &[Guest]) -> bool {
        let lies = |g: &Guest| self.state.sites.get(&site).is_some_and(|s| s.accounts.get(&g.key).copied().unwrap_or(0) > 0);
        guests.iter().any(|g| (g.rot || g.enter) && lies(g))
            || firsts.iter().any(|first| {
                let group = &self.state.population.groups[first];
                guests.iter().any(|g| (g.feed || g.leak || !group.entity.alive) && held(group, &g.key).is_ok_and(|n| n > 0))
            })
    }

    /// Gives the place's hosted stocks the turn that falls now. Nothing is written unless every
    /// body the turn met could be read.
    pub(super) fn host_turn(
        &mut self,
        plan: &mut Plan,
        seen: &mut HashMap<usize, Seen>,
        guests: &[Guest],
        site: Id,
        firsts: &[Id],
        tally: &mut Tally,
    ) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let Some(rule) = rules.hosting.as_ref().filter(|_| self.stirred(site, firsts, guests)) else { return Ok(()) };
        let s = self.state.sites.get(&site).ok_or("a settled place is missing")?;
        let value = |key: &str| s.accounts.get(key).copied().unwrap_or(0);
        let mut ground: Vec<u64> = guests.iter().map(|g| value(&g.key)).collect();
        let mut dead = [DETRITUS, SOIL].map(|key| if matter(rules, key) { value(key) } else { 0 });
        let was = (ground.clone(), dead);
        let mut pieces = Vec::with_capacity(firsts.len());
        for &first in firsts {
            let g = &self.state.population.groups[&first];
            let stock = guests.iter().map(|guest| held(g, &guest.key)).collect::<Result<Vec<u64>>>()?;
            pieces.push(Piece { origin: first, from: 0, to: g.count, alive: g.entity.alive, stock, body: None, changed: false });
        }
        let (mut entered, mut drained) = (0u64, 0u64);
        for (g, guest) in guests.iter().enumerate() {
            // A host takes its turn for a stock it held as the turn began.
            let mut listed: Vec<bool> = pieces.iter().map(|p| p.stock[g] > 0).collect();
            if ground[g] > 0 && guest.rot {
                let mut want = hosted_share(ground[g], rule.take);
                for have in &mut dead {
                    let n = want.min(*have);
                    (*have, ground[g], want) = (*have - n, ground[g] + n, want - n);
                }
            }
            if ground[g] > 0 && guest.enter {
                entered += self.enter(rule, guest, g, &mut ground[g], &mut pieces, &mut listed);
            }
            for i in (0..pieces.len()).filter(|i| listed[*i]) {
                let stock = pieces[i].stock[g];
                if stock == 0 {
                    continue;
                }
                if !pieces[i].alive {
                    ground[g] += stock;
                    (pieces[i].stock[g], pieces[i].changed) = (0, true);
                    continue;
                }
                if !guest.feed && !guest.leak {
                    continue;
                }
                let Some((form, tissue, own)) = self.hosted_body(plan, seen, &mut pieces[i])? else { continue };
                let n = if guest.feed { fed(pieces[i].count(), stock, tissue, rule.take) } else { 0 };
                if n > 0 {
                    let p = &mut pieces[i];
                    (p.body, p.changed) = (Some((form, tissue - n, own)), true);
                    p.stock[g] += n;
                    drained += n;
                }
            }
        }
        tally.entered += entered;
        tally.drained += drained;
        self.write_pieces(plan, guests, &pieces)?;
        if (&ground, dead) != (&was.0, was.1) {
            let s = self.state.sites.get(&site).ok_or("a settled place is missing")?;
            if let Some(j) = &mut self.journal {
                j.site(site, s);
            }
            let accounts = &mut self.state.sites.get_mut(&site).ok_or("a settled place is missing")?.accounts;
            for (guest, (before, now)) in guests.iter().zip(was.0.iter().zip(&ground)) {
                set(accounts, &guest.key, *before, *now);
            }
            for (key, (before, now)) in [DETRITUS, SOIL].into_iter().zip(was.1.into_iter().zip(dead)) {
                set(accounts, key, before, now);
            }
        }
        Ok(())
    }

    /// A stock enters the living bodies standing here in identity order: each takes the rule's
    /// share of what the ground still holds. Returns the members entered.
    fn enter(&self, rule: &Hosting, guest: &Guest, g: usize, ground: &mut u64, pieces: &mut Vec<Piece>, listed: &mut Vec<bool>) -> u64 {
        let (mut i, mut all) = (0, 0u64);
        while i < pieces.len() && *ground > 0 {
            let e = &self.state.population.groups[&pieces[i].origin].entity;
            let host = e.alive && e.lineage != guest.key && e.kingdom != "kingdom:world" && !crate::directing::is_participant(e);
            let (mut members, mut given) = (0u64, 0u64);
            while host && members < pieces[i].count() {
                let n = hosted_share(*ground, rule.send);
                if n == 0 {
                    break;
                }
                (*ground, given, members) = (*ground - n, given + n, members + 1);
            }
            if host && members == 0 {
                break;
            }
            if members > 0 {
                if members < pieces[i].count() && pieces[i].stock[g] == 0 {
                    let rest = pieces[i].cut(members);
                    pieces.insert(i + 1, rest);
                    listed.insert(i + 1, false);
                }
                pieces[i].stock[g] += given;
                pieces[i].changed = true;
                all += members;
            }
            i += 1;
        }
        all
    }

    /// Writes the pieces back as cohorts: each keeps its cohort's body and holds its own share
    /// of the pool. A body its stock has left holds none of it.
    fn write_pieces(&mut self, plan: &Plan, guests: &[Guest], pieces: &[Piece]) -> Result<()> {
        let mut i = 0;
        while i < pieces.len() {
            let origin = pieces[i].origin;
            let j = i + pieces[i..].iter().take_while(|p| p.origin == origin).count();
            if pieces[i..j].iter().all(|p| !p.changed) {
                i = j;
                continue;
            }
            let was = self.state.population.groups.get(&origin).cloned().ok_or("a settled cohort is missing")?;
            self.log(origin);
            self.state.population.groups.remove(&origin);
            let (mut births, mut left) = (was.offspring.clone(), was.count);
            for p in &pieces[i..j] {
                let count = p.count();
                let mut pool: Pool =
                    was.pool.iter().map(|(k, v)| (k.clone(), span(*v, p.from, p.to, was.count))).filter(|(_, v)| *v != 0).collect();
                let mut entity = Arc::clone(&was.entity);
                for (guest, &stock) in guests.iter().zip(&p.stock) {
                    let own = entity.accounts.get(&guest.key).copied().unwrap_or(0);
                    if stock == 0 && own > 0 {
                        Arc::make_mut(&mut entity).accounts.remove(&guest.key);
                    }
                    let delta = if stock == 0 { 0 } else { i128::from(stock) - i128::from(own) * i128::from(count) };
                    if delta == 0 {
                        pool.remove(&guest.key);
                    } else {
                        pool.insert(guest.key.clone(), delta);
                    }
                }
                if let Some((form, tissue, own)) = p.body {
                    pool_tissue(&mut pool, &plan.forms[form].tissue, tissue, count, own);
                }
                let [mut mine, odd, rest] = offspring::split(births.as_ref(), count, left - count, left);
                offspring::merge(&mut mine, odd.as_ref());
                (births, left) = (rest, left - count);
                self.put(origin + p.from, Cohort { count, entity, pool, offspring: mine });
            }
            i = j;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_shares_a_total_by_position_and_loses_nothing() {
        for total in [-7i128, 0, 3, 10, 43] {
            let parts = [span(total, 0, 2, 10), span(total, 2, 7, 10), span(total, 7, 10, 10)];
            assert_eq!(parts.iter().sum::<i128>(), total);
        }
        assert_eq!(span(3, 0, 5, 10), 1);
        assert_eq!(span(3, 5, 10, 10), 2);
    }

    #[test]
    fn a_stock_takes_a_unit_a_member_at_least_and_no_more_than_the_member_holds() {
        // Ten members, one unit of stock each: a unit from each.
        assert_eq!(fed(10, 10, 100, [1, 10]), 10);
        // Three members carry the thirty: a tenth of ten each.
        assert_eq!(fed(3, 30, 100, [1, 10]), 3);
        // Sixty over three: two each.
        assert_eq!(fed(3, 60, 100, [1, 10]), 6);
        // Four units of stock among ten members: the four that carry one lose one.
        assert_eq!(fed(10, 4, 100, [1, 10]), 4);
        // A member holding nothing gives nothing: five units of tissue over ten members.
        assert_eq!(fed(10, 10, 5, [1, 10]), 5);
        assert_eq!(fed(10, 10, 0, [1, 10]), 0);
        assert_eq!(fed(2, 400, 30, [1, 10]), 30);
    }
}
