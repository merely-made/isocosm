//! Minute routes are clearance paths. Only the next root is committed;
//! exact foot contacts belong to that stand, not to every search edge.
use super::*;

pub(super) fn find(
    input: &Input,
    checks: &mut embodiment::StrideChecks<'_>,
) -> Result<RouteSearch> {
    let start = &input.before;
    let terrain = &input.terrain;
    let mut ground = embodiment::Grounding::new(&terrain.volume);
    let mut stands = embodiment::Grounding::new(&terrain.volume)
        .with_articulation(!start.feet.is_empty())
        .with_walking(input.walking)
        .with_balance(input.balance.clone());
    let local = embodiment::boxes(
        &input.document,
        &Pose {
            yaw: start.yaw,
            ..Default::default()
        },
    )?;
    let score = |boxes: &[embodiment::Box3]| {
        input
            .foods
            .iter()
            .map(|(id, food)| (gap(boxes, food), *id))
            .min()
    };
    let mut report = RouteSearch::default();
    let mut queue = BTreeSet::from([(0, 0u64, start.at)]);
    let mut seen = BTreeMap::from([(start.at, (0u64, None, start.clone()))]);
    while let Some((_, cost, at)) = queue.pop_first() {
        let (best, _, pose) = &seen[&at];
        if cost != *best {
            continue;
        }
        let pose = pose.clone();
        let occupied = if cost <= 1 {
            embodiment::boxes(&input.document, &pose)?
        } else {
            embodiment::translated(&local, at)?
        };
        if let Some((_, id)) = score(&occupied).filter(|(dist, _)| *dist <= input.reach) {
            if cost > 0 {
                let mut path = Vec::new();
                let mut here = Some(at);
                while let Some(root) = here {
                    let (_, parent, step) = &seen[&root];
                    path.push(step.clone());
                    here = *parent;
                }
                path.reverse();
                report.route = Some(FoodRoute {
                    target: id,
                    path,
                    strides: vec![],
                });
            }
            break;
        }
        for mut next in embodiment::neighbours_from_boxes(
            &terrain.places,
            &input.profile,
            &local,
            &pose,
            &mut ground,
        ) {
            let mut occupied = embodiment::translated(&local, next.at)?;
            if checks.blockers().hits(&occupied) {
                continue;
            }
            if cost == 0 && !start.feet.is_empty() {
                let Ok(stand) = stands.at(&input.document, next.at[0], next.at[2], start.yaw)
                else {
                    report.refused_edges += 1;
                    continue;
                };
                if terrain.places.place_at(stand.at) != terrain.places.place_at(next.at)
                    || stand.at[1].abs_diff(at[1]) > u64::from(input.profile.body.climb)
                {
                    continue;
                }
                occupied = embodiment::boxes(&input.document, &stand)?;
                if checks.blockers().hits(&occupied) {
                    continue;
                }
                next = stand;
            }
            report.checked_edges += 1;
            if seen
                .get(&next.at)
                .is_some_and(|(known, _, _)| *known <= cost + 1)
            {
                continue;
            }
            if seen.len() >= input.nodes && !seen.contains_key(&next.at) {
                report.exhausted = true;
                continue;
            }
            let estimate = score(&occupied).map_or(0, |(d, _)| d.saturating_sub(input.reach));
            queue.insert((estimate.saturating_add(cost + 1), cost + 1, next.at));
            seen.insert(next.at, (cost + 1, Some(at), next));
        }
    }
    report.nodes = seen.len();
    Ok(report)
}
