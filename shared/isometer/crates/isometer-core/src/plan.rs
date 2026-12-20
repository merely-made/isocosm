use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Facing {
    Front,
    Back,
    Left,
    Right,
    Above,
    Below,
}

impl Facing {
    pub fn axis(self) -> (usize, i32) {
        match self {
            Facing::Right => (0, 1),
            Facing::Left => (0, -1),
            Facing::Above => (1, 1),
            Facing::Below => (1, -1),
            Facing::Back => (2, 1),
            Facing::Front => (2, -1),
        }
    }

    pub fn mirrored(self) -> Self {
        match self {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
            other => other,
        }
    }

    pub fn is_lateral(self) -> bool {
        matches!(self, Facing::Left | Facing::Right)
    }

    pub const ALL: [Facing; 6] = [
        Facing::Front,
        Facing::Back,
        Facing::Left,
        Facing::Right,
        Facing::Above,
        Facing::Below,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    Mass,
    Limb,
    Plate,
    Sensor,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Mass, Role::Limb, Role::Plate, Role::Sensor];

    fn index(self) -> usize {
        match self {
            Role::Mass => 0,
            Role::Limb => 1,
            Role::Plate => 2,
            Role::Sensor => 3,
        }
    }
}

pub fn classify(half_extent: [i32; 3]) -> Role {
    let e: [i32; 3] = [
        half_extent[0].abs().max(1),
        half_extent[1].abs().max(1),
        half_extent[2].abs().max(1),
    ];
    let max = e[0].max(e[1]).max(e[2]);
    let min = e[0].min(e[1]).min(e[2]);

    if max <= 1 {
        return Role::Sensor;
    }
    let long = e.iter().filter(|d| **d * 2 >= max).count();
    match long {
        1 => Role::Limb,
        2 if min * 2 <= max => Role::Plate,
        _ => Role::Mass,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Symmetry {
    #[default]
    Bilateral,
    Radial,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BodyPlan {
    pub symmetry: Symmetry,
    preferences: [Facing; 4],
    pub tolerance: u8,
}

impl Default for BodyPlan {
    fn default() -> Self {
        Self {
            symmetry: Symmetry::Bilateral,
            preferences: [Facing::Below, Facing::Right, Facing::Above, Facing::Front],
            tolerance: 2,
        }
    }
}

impl BodyPlan {
    pub fn preference(&self, role: Role) -> Facing {
        self.preferences[role.index()]
    }

    pub fn set_preference(&mut self, role: Role, facing: Facing) {
        self.preferences[role.index()] = facing;
    }

    pub fn candidates(&self, role: Role) -> Vec<Facing> {
        let preferred = self.preference(role);
        let mut out = vec![preferred];
        if self.symmetry == Symmetry::Bilateral && preferred.is_lateral() {
            out.push(preferred.mirrored());
        }
        for facing in Facing::ALL {
            if out.len() > self.tolerance as usize {
                break;
            }
            if !out.contains(&facing) {
                out.push(facing);
            }
        }
        out
    }

    pub fn mirrors(&self, facing: Facing) -> bool {
        self.symmetry == Symmetry::Bilateral && facing.is_lateral()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_reads_as_role() {
        assert_eq!(classify([1, 1, 1]), Role::Sensor);
        assert_eq!(classify([6, 1, 1]), Role::Limb);
        assert_eq!(classify([5, 1, 5]), Role::Plate);
        assert_eq!(classify([3, 3, 3]), Role::Mass);
    }

    #[test]
    fn a_long_thing_is_a_limb_on_any_axis() {
        assert_eq!(classify([1, 8, 1]), Role::Limb);
        assert_eq!(classify([1, 1, 8]), Role::Limb);
    }

    #[test]
    fn lateral_facings_mirror_and_others_do_not() {
        assert_eq!(Facing::Left.mirrored(), Facing::Right);
        assert_eq!(Facing::Front.mirrored(), Facing::Front);
        assert!(Facing::Left.is_lateral());
        assert!(!Facing::Above.is_lateral());
    }

    #[test]
    fn bilateral_plans_mirror_lateral_growth_only() {
        let plan = BodyPlan::default();
        assert!(plan.mirrors(Facing::Right));
        assert!(!plan.mirrors(Facing::Above));
    }

    #[test]
    fn other_symmetries_do_not_mirror() {
        let plan = BodyPlan {
            symmetry: Symmetry::None,
            ..Default::default()
        };
        assert!(!plan.mirrors(Facing::Right));
    }

    #[test]
    fn candidates_lead_with_the_preference_then_its_mirror() {
        let plan = BodyPlan::default();
        let candidates = plan.candidates(Role::Limb);
        assert_eq!(candidates[0], Facing::Right, "the plan's preference wins");
        assert_eq!(candidates[1], Facing::Left, "then its mirror");
    }

    #[test]
    fn tolerance_bounds_how_far_growth_wanders() {
        let strict = BodyPlan {
            tolerance: 0,
            ..Default::default()
        };
        assert_eq!(strict.candidates(Role::Mass).len(), 1);
        let loose = BodyPlan {
            tolerance: 5,
            ..Default::default()
        };
        assert!(loose.candidates(Role::Mass).len() > 1);
    }

    #[test]
    fn editing_a_preference_changes_where_growth_goes() {
        let mut plan = BodyPlan::default();
        plan.set_preference(Role::Limb, Facing::Above);
        assert_eq!(plan.candidates(Role::Limb)[0], Facing::Above);
    }
}
