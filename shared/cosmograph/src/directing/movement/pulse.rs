use super::*;
use crate::simulation::Simulation;

const DIRECTIONS: [[i8; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 0, 1],
    [0, 0, -1],
    [0, 1, 0],
    [0, -1, 0],
];

impl Simulation {
    pub fn movement_beat(
        &self,
        actor: Id,
        chosen: Option<[i8; 3]>,
        heading: Option<[i8; 3]>,
    ) -> Result<Demonstration> {
        let body = self
            .body_at_start(actor)
            .ok_or("missing movement teacher")?;
        let here = self
            .spatial_pose_at_start(actor)
            .ok_or("unplaced movement teacher")?;
        let smell = self.smell_radius(actor);
        let sees = self.sense_reach(actor) > 0;
        let food = self.placement_food(actor, here.site);
        let eats=self.genesis.rules.processes.values().any(|p| super::super::choice::hunts(p)
            && p.feeding_part(body).is_ok()
            && p.requires.iter().all(|q|!matches!(q,crate::rules::Query::Trait{who:crate::rules::Binding::Actor,key} if !body.traits.contains(key))));
        let own = crate::anatomy::own(&self.genesis.rules, &body.lineage);
        let reserve = own
            .reserve
            .or(own.tissue)
            .map(|k| crate::anatomy::held(body, &self.genesis.rules, &k));
        let mut readings = Vec::new();
        for (&id, at) in &self.state.spatial_poses {
            if id == actor || at.site != here.site {
                continue;
            }
            let Some(other) = self.body_at_start(id).filter(|e| e.alive) else {
                continue;
            };
            let gap = (0..3)
                .map(|k| here.pose.at[k].abs_diff(at.pose.at[k]))
                .max()
                .unwrap();
            if gap > 1 && !self.detects_body(actor, id) {
                continue;
            }
            readings.push((
                at.pose.at,
                other.lineage == body.lineage,
                food.contains_key(&id),
            ));
        }
        let at_step = |dir: [i8; 3]| {
            let mut values = [0i16; 3];
            for (pos, kin, edible) in &readings {
                let gap = (0..3)
                    .map(|k| {
                        here.pose.at[k]
                            .saturating_add(i64::from(dir[k]))
                            .abs_diff(pos[k])
                    })
                    .max()
                    .unwrap();
                if gap <= 1 {
                    let n = usize::from(!*kin);
                    values[n] = values[n].saturating_add(1);
                }
                if *edible && gap <= smell.max(1) {
                    values[2] = values[2].max((UNIT as u64).saturating_sub(gap) as i16);
                }
            }
            values
        };
        let local = at_step([0; 3]);
        let mut choices = Vec::new();
        for dir in std::iter::once([0; 3]).chain(DIRECTIONS) {
            let [kin, rivals, food] = at_step(dir);
            let stay = dir == [0; 3];
            let mut step = Step::new(if stay { To::Stay } else { To::Cell(dir) })
                .read(Input::Up, i16::from(dir[1] > 0))
                .read(Input::Down, i16::from(dir[1] < 0))
                .read(Input::Crowding, local[0].saturating_add(local[1]));
            if let Some(v) = reserve {
                step = step.read(Input::Reserve, v.min(UNIT as u64) as i16);
            }
            if sees || stay || kin > 0 || rivals > 0 {
                step = step
                    .read(Input::Kin, kin - local[0])
                    .read(Input::Rivals, rivals)
                    .read(Input::RivalSlope, rivals - local[1]);
            }
            if eats && (stay || sees || smell > 0 || food > 0) {
                step = step
                    .read(Input::Food, food)
                    .read(Input::Need, i16::from(self.seeks_food(actor) && food > 0));
                if smell > 0 {
                    step = step.read(Input::FoodSlope, food - local[2]);
                }
            }
            if let Some(last) = heading {
                step = step
                    .read(Input::Ahead, i16::from(last == dir))
                    .read(Input::Back, i16::from(last.map(i8::saturating_neg) == dir));
                if last[1] == 0 {
                    let turn = i16::from(last[0]) * i16::from(dir[2])
                        - i16::from(last[2]) * i16::from(dir[0]);
                    step = step
                        .read(Input::Left, i16::from(turn < 0))
                        .read(Input::Right, i16::from(turn > 0));
                }
            }
            choices.push(step);
        }
        Demonstration::new(
            self.state.tick,
            actor,
            choices,
            chosen.map_or(To::Stay, To::Cell),
        )
    }
}
