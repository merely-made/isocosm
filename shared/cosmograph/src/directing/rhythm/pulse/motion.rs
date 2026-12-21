use super::*;
use crate::spatial::{
    Pose,
    embodiment::{self, Box3},
};
use isometer_space::places::PlaceId;

pub(super) struct Move<'a> {
    pub function: &'a str,
    pub direction: [i8; 3],
    pub distance: u32,
    pub strength: u64,
}

struct Claim {
    site: Id,
    before: Vec<Box3>,
    after: Vec<Box3>,
    pose: Pose,
    patch: PlaceId,
}

fn claim(sim: &Simulation, actor: Id, motion: &Move<'_>) -> Result<Claim> {
    let current = sim
        .spatial_pose_at_start(actor)
        .filter(|r| r.travel.is_none())
        .ok_or("motion requires a placed resident")?;
    let t = sim
        .genesis()
        .rules
        .spatial_templates
        .as_ref()
        .ok_or("spatial templates absent")?;
    let body = sim
        .state()
        .population
        .get(actor)
        .ok_or("missing performer")?;
    let doc = body.body.as_ref().ok_or("body geometry absent")?;
    let mut pose = current.pose.clone();
    if !pose.feet.is_empty() {
        return Err("a rigid move cannot drag articulated feet".into());
    }
    for (c, d) in pose.at.iter_mut().zip(motion.direction) {
        *c = c
            .checked_add(i64::from(d))
            .ok_or("motion coordinate overflow")?;
    }
    let window = embodiment::site_window(t, pose.at);
    let ground = sim.site_geometry(current.site, &window, t.places)?;
    let volume = &ground.volume;
    let patch = ground
        .places
        .place_at(pose.at)
        .ok_or("destination has no patch")?;
    let eye = [0, 1, 2].map(|k| pose.at[k].checked_add(t.eye[k]));
    let [Some(x), Some(y), Some(z)] = eye else {
        return Err("eye coordinate overflow".into());
    };
    if !embodiment::same_medium(volume, pose.at, [x, y, z])
        || ground.places.place_at([x, y, z]) != Some(patch)
    {
        return Err("eye outside the destination patch".into());
    }
    embodiment::check_stroke(sim, volume, body, &current.pose)?;
    embodiment::check_stroke(sim, volume, body, &pose)?;
    if embodiment::air(volume, current.pose.at) != embodiment::air(volume, pose.at) {
        return Err("rigid motion crosses a medium boundary".into());
    }
    Ok(Claim {
        site: current.site,
        before: embodiment::boxes(doc, &current.pose)?,
        after: embodiment::boxes(doc, &pose)?,
        pose,
        patch,
    })
}

fn overlap_during_step(a: &Claim, b: &Claim) -> bool {
    if a.site != b.site {
        return false;
    }
    a.before.iter().zip(&a.after).any(|(before, after)| {
        b.before.iter().zip(&b.after).any(|(from, to)| {
            (0..3).all(|k| {
                let sum = |x: i64, y: i64| i128::from(x) + i128::from(y);
                sum(before[0][k], after[0][k]) < sum(from[1][k], to[1][k])
                    && sum(from[0][k], to[0][k]) < sum(before[1][k], after[1][k])
            })
        })
    })
}

fn decide(
    sim: &Simulation,
    beats: &BTreeMap<Id, Beat>,
    motion: &BTreeMap<Id, Move<'_>>,
    claims: &BTreeMap<Id, Claim>,
) -> Result<BTreeSet<Id>> {
    let mut losers = BTreeSet::new();
    let swim = |id| Swim {
        beat: &beats[&id],
        function: motion[&id].function,
        strength: motion[&id].strength,
    };
    for (&id, a) in claims {
        for (&other, b) in claims.range(..id) {
            if a.site != b.site {
                continue;
            }
            if embodiment::intersects(&a.after, &b.after) || overlap_during_step(a, b) {
                losers.extend(Passage::contest(1, &[swim(id), swim(other)])?.blocked);
            }
        }
    }
    let mut occupied: BTreeMap<Id, Vec<Box3>> = BTreeMap::new();
    for (&id, at) in &sim.state().spatial_poses {
        if claims.contains_key(&id) && !losers.contains(&id) {
            continue;
        }
        if !claims.values().any(|c| c.site == at.site) {
            continue;
        }
        if let Some(boxes) = sim.current_placed_boxes(id, at.site) {
            occupied.entry(at.site).or_default().extend(boxes);
        }
    }
    loop {
        let prior = losers.len();
        for (&id, c) in claims {
            if !losers.contains(&id)
                && occupied
                    .get(&c.site)
                    .is_some_and(|o| embodiment::intersects(o, &c.after))
            {
                losers.insert(id);
                occupied
                    .entry(c.site)
                    .or_default()
                    .extend_from_slice(&c.before);
            }
        }
        if prior == losers.len() {
            break;
        }
    }
    Ok(losers)
}

pub(super) fn apply(
    sim: &mut Simulation,
    mut motion: BTreeMap<Id, Move<'_>>,
    report: &mut Report,
) -> Result<()> {
    let mut travelled = BTreeMap::<Id, u32>::new();
    while !motion.is_empty() {
        let mut claims = BTreeMap::new();
        let mut done = BTreeSet::new();
        let mut write = |id: Id, result| {
            let sound = report
                .sounds
                .get_mut(&id)
                .unwrap()
                .get_mut(motion[&id].function)
                .unwrap();
            sound.result = Some(result);
        };
        for (&id, m) in &motion {
            match claim(sim, id, m) {
                Ok(c) => {
                    claims.insert(id, c);
                },
                Err(why) => {
                    if !travelled.contains_key(&id) {
                        write(id, ResultOfPlay::Blocked(why));
                    }
                    done.insert(id);
                },
            }
        }
        let losers = decide(sim, &report.beats, &motion, &claims)?;
        for (id, c) in claims {
            if losers.contains(&id) {
                if !travelled.contains_key(&id) {
                    write(
                        id,
                        ResultOfPlay::Blocked("passage occupied or contested".into()),
                    );
                }
                done.insert(id);
            } else {
                let at = c.pose.at;
                sim.publish_pose(id, c.site, c.pose, c.patch)?;
                let n = travelled.entry(id).or_default();
                *n += 1;
                write(id, ResultOfPlay::Moved { cells: *n, at });
                if *n == motion[&id].distance {
                    done.insert(id);
                }
            }
        }
        motion.retain(|id, _| !done.contains(id));
    }
    for &id in report
        .beats
        .keys()
        .filter(|id| !travelled.contains_key(*id))
    {
        let Some(placed) = sim.spatial_pose_at_start(id) else {
            continue;
        };
        let body = sim.state().population.get(id).ok_or("performer absent")?;
        if crate::generate::Adaptations::from_traits(&body.traits)
            .is_some_and(|a| !a.needs_buoyancy && a.suitable(true))
            && let Some(t) = sim.genesis().rules.spatial_templates.as_ref()
        {
            let window = embodiment::site_window(t, placed.pose.at);
            let terrain = sim.site_geometry(placed.site, &window, t.places)?;
            if terrain.volume.material(placed.pose.at) == Some(terrain.volume.materials.water) {
                embodiment::check_member(sim, &terrain.volume, body, &placed.pose)?;
            }
        }
    }
    Ok(())
}
