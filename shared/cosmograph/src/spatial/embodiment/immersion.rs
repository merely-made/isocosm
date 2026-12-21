use super::*;
use crate::generate::Adaptations;

pub(crate) fn same_medium(volume: &Volume, at: [i64; 3], eye: [i64; 3]) -> bool {
    (air(volume, at) && air(volume, eye))
        || (volume.material(at) == Some(volume.materials.water)
            && volume.material(eye) == Some(volume.materials.water))
}

pub(crate) fn check_stroke(
    sim: &Simulation,
    volume: &Volume,
    member: &Entity,
    pose: &Pose,
) -> Result<()> {
    if volume.material(pose.at) == Some(volume.materials.water) {
        immersed(volume, member, pose, true).map(|_| ())
    } else {
        check_member(sim, volume, member, pose)
    }
}

pub(super) fn immersed(
    volume: &Volume,
    member: &Entity,
    pose: &Pose,
    active: bool,
) -> Result<bool> {
    let wet = volume.material(pose.at) == Some(volume.materials.water);
    let traits = Adaptations::from_traits(&member.traits);
    let fits = traits.map_or(!wet, |a| a.suitable(wet));
    if !fits {
        return Err("body cannot sustain itself in this medium".into());
    }
    if !wet {
        return Ok(false);
    }
    if !pose.feet.is_empty() {
        return Err("water cannot bear a walking stance".into());
    }
    let document = member.body.as_ref().ok_or("immersed body absent")?;
    let occupied = boxes(document, pose)?;
    check_water(
        volume,
        &occupied,
        active || traits.is_some_and(|a| a.needs_buoyancy),
    )?;
    Ok(true)
}

fn check_water(volume: &Volume, occupied: &[Box3], mut supported: bool) -> Result<()> {
    for &[lo, hi] in occupied {
        for x in lo[0]..hi[0] {
            for z in lo[2]..hi[2] {
                supported |= contacts::supported(
                    volume,
                    [x, lo[1].checked_sub(1).ok_or("body support overflow")?, z],
                );
                for y in lo[1]..hi[1] {
                    if volume.material([x, y, z]) != Some(volume.materials.water) {
                        return Err("immersed body leaves water or intersects terrain".into());
                    }
                }
            }
        }
    }
    if !supported {
        return Err(
            "suspension at rest unresolved: no solid contact, buoyant support or active stroke"
                .into(),
        );
    }
    Ok(())
}

impl Grounding<'_> {
    pub(super) fn separated(&self, blocked: &[Box3]) -> Vec<Box3> {
        let separated: Vec<_> = blocked
            .iter()
            .map(|[lo, hi]| {
                [
                    [0, 1, 2].map(|k| lo[k].saturating_sub(if k == 1 { 0 } else { self.spacing })),
                    [0, 1, 2].map(|k| hi[k].saturating_add(if k == 1 { 0 } else { self.spacing })),
                ]
            })
            .collect();
        separated
    }

    pub fn find_member(
        &mut self,
        member: &Entity,
        centre: [i64; 3],
        yaw: Yaw,
        eye: [i64; 3],
        blocked: &[Box3],
        meals: Option<&[FoodStand]>,
    ) -> Result<Pose> {
        let doc = member.body.as_ref().ok_or("habitat body absent")?;
        let traits = Adaptations::from_traits(&member.traits);
        let dry = traits.is_none_or(|a| a.suitable(false));
        let wet = traits.is_some_and(|a| a.suitable(true));
        let here = wet && !self.volume.water_spans(centre[0], centre[2]).is_empty();
        let on_land = |ground: &mut Self| match meals {
            Some(foods) => ground.near_food(doc, centre, yaw, blocked, foods),
            None => ground.find(
                doc,
                centre,
                yaw,
                SEARCH_REACH,
                SEARCH_STRIDE,
                SEARCH_CANDIDATES,
                blocked,
            ),
        };
        match (dry, wet, here) {
            (false, false, _) => Err("body has no suitable habitat".into()),
            (true, false, _) => on_land(self),
            (false, true, _) => self.in_water(member, centre, yaw, eye, blocked),
            (true, true, true) => self
                .in_water(member, centre, yaw, eye, blocked)
                .or_else(|_| on_land(self)),
            (true, true, false) => {
                on_land(self).or_else(|_| self.in_water(member, centre, yaw, eye, blocked))
            },
        }
    }

    fn in_water(
        &self,
        member: &Entity,
        centre: [i64; 3],
        yaw: Yaw,
        eye: [i64; 3],
        blocked: &[Box3],
    ) -> Result<Pose> {
        let doc = member.body.as_ref().ok_or("immersed body absent")?;
        let local = boxes(
            doc,
            &Pose {
                yaw,
                ..Pose::default()
            },
        )?;
        let floor = local
            .iter()
            .map(|b| b[0][1])
            .min()
            .unwrap()
            .min(eye[1])
            .min(0);
        let top = local
            .iter()
            .map(|b| b[1][1])
            .max()
            .unwrap()
            .max(eye[1].saturating_add(1))
            .max(1);
        let separated = self.separated(blocked);
        let floating = Adaptations::from_traits(&member.traits).is_some_and(|a| a.needs_buoyancy);
        let mut tried = 0;
        for ring in (0..=SEARCH_REACH).step_by(SEARCH_STRIDE) {
            for x in (centre[0].saturating_sub(ring)..=centre[0].saturating_add(ring))
                .step_by(SEARCH_STRIDE)
            {
                for z in (centre[2].saturating_sub(ring)..=centre[2].saturating_add(ring))
                    .step_by(SEARCH_STRIDE)
                {
                    if x.abs_diff(centre[0]).max(z.abs_diff(centre[2])) != ring as u64 {
                        continue;
                    }
                    tried += 1;
                    if tried > SEARCH_CANDIDATES {
                        return Err("immersed placement budget exhausted".into());
                    }
                    for [lo, hi] in self.volume.water_spans(x, z) {
                        let low = lo.saturating_sub(floor);
                        let high = hi.saturating_sub(top);
                        if low > high {
                            continue;
                        }
                        for y in [centre[1].clamp(low, high), low, high] {
                            let pose = Pose {
                                at: [x, y, z],
                                yaw,
                                ..Pose::default()
                            };
                            let occupied = translated(&local, pose.at)?;
                            let cell = [0, 1, 2].map(|k| pose.at[k].saturating_add(eye[k]));
                            if !intersects(&occupied, &separated)
                                && same_medium(self.volume, pose.at, cell)
                                && check_water(self.volume, &occupied, floating).is_ok()
                            {
                                return Ok(pose);
                            }
                        }
                    }
                }
            }
        }
        Err("no immersed whole-body placement in the declared search".into())
    }
}
