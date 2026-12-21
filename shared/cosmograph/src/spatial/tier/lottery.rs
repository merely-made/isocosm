use super::*;

#[derive(Default)]
pub(super) struct Candidates {
    pub members: u64,
    pub inside: u64,
    pub free: u64,
    spans: Vec<(u64, Id)>,
}

impl Candidates {
    fn append(&mut self, start: Id, end: Id) {
        if start < end {
            self.spans.push((self.free, start));
            self.free += end - start;
        }
    }

    pub fn for_frame(sim: &Simulation, site: Id, frame: &Region) -> Self {
        let mut available = Self::default();
        let state = sim.state();
        let bed = sim.genesis().rules.soil_beds.get(&site);
        for (&first, group) in &state.population.groups {
            let e = &group.entity;
            if !e.alive
                || e.body.is_none()
                || e.resident_site() != Some(site)
                || crate::directing::is_participant(e)
            {
                continue;
            }
            let end = first + group.count;
            let rooted = bed.is_some_and(|b| b.rooted(e));
            let mut excluded = BTreeSet::new();
            if let Some(bed) = bed {
                excluded.extend(bed.colonies.range(first..end).map(|(&id, _)| id));
            }
            for (&id, pose) in state.spatial_poses.range(first..end) {
                if excluded.insert(id) {
                    available.members += 1;
                    available.inside += u64::from(frame.frames(pose.site, pose.pose.at));
                }
            }
            if !rooted {
                let mut start = first;
                for id in excluded {
                    available.append(start, id);
                    start = id + 1;
                }
                available.append(start, end);
            }
        }
        available.members += available.free;
        available
    }

    fn member(&self, index: u64) -> Id {
        let slot = self.spans.partition_point(|&(start, _)| start <= index);
        let (start, id) = self.spans[slot - 1];
        id + (index - start)
    }

    pub fn draw(self, seed: u64, site: Id, tick: Tick) -> impl Iterator<Item = Id> {
        let mut swaps = BTreeMap::new();
        (0..self.free).rev().map(move |last| {
            let at = crate::draw(seed, "frame-draw", &[site, tick, last]) % (last + 1);
            let index = swaps.remove(&at).unwrap_or(at);
            if at != last {
                let tail = swaps.remove(&last).unwrap_or(last);
                swaps.insert(at, tail);
            }
            self.member(index)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervals_draw_without_replacement_and_do_not_reveal_group_splits() {
        let run = |spans: &[(u64, u64)]| {
            let mut c = Candidates::default();
            for &(a, b) in spans {
                c.append(a, b);
            }
            c.draw(1417, 98, 15).collect::<Vec<_>>()
        };
        let ids = run(&[(3, 9), (10, 18)]);
        assert_eq!(ids, run(&[(3, 5), (5, 9), (10, 13), (13, 18)]));
        assert_eq!(ids.len(), 14);
        assert_eq!(
            ids.iter().copied().collect::<BTreeSet<_>>(),
            (3..9).chain(10..18).collect()
        );
        assert_ne!(ids, run(&[(3, 18)]));
    }

    #[test]
    fn a_trillion_lives_require_one_interval_and_only_the_drawn_swaps() {
        let mut c = Candidates::default();
        c.append(1024, 1_000_000_001_024);
        assert_eq!(c.spans.len(), 1);
        let ids = c.draw(1417, 98, 15).take(256).collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), 256);
        assert!(ids.iter().all(|id| (1024..1_000_000_001_024).contains(id)));
    }
}
