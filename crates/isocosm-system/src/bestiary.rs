use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonsterAction {
    pub name: String,
    pub desc: String,
    pub to_hit: Option<i32>,
    pub damage: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Monster {
    pub key: String,
    pub name: String,
    pub size: String,
    pub kind: String,
    pub alignment: String,
    pub armor_class: i32,
    pub hit_points: i32,
    pub hit_dice: String,
    pub speed_ft: i32,
    pub abilities: [i32; 6],
    pub challenge_rating: f32,
    pub xp: i32,
    pub actions: Vec<MonsterAction>,
    pub sprite: String,
}

impl Monster {
    pub fn ability_mod(&self, i: usize) -> i32 {
        (self.abilities[i] - 10).div_euclid(2)
    }

    pub fn cr_label(&self) -> String {
        let cr = self.challenge_rating;
        if cr == 0.125 {
            "1/8".into()
        } else if cr == 0.25 {
            "1/4".into()
        } else if cr == 0.5 {
            "1/2".into()
        } else {
            format!("{}", cr as i32)
        }
    }
}

pub fn srd_bestiary() -> Vec<Monster> {
    crate::items::srd_records("monsters")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bestiary_loads_and_is_statted() {
        let b = srd_bestiary();
        assert!(b.len() > 50, "vendored bestiary should be the full SRD set");
        let goblin = b.iter().find(|m| m.key == "goblin").unwrap();
        assert_eq!(goblin.armor_class, 15);
        assert_eq!(goblin.hit_points, 7);
        assert_eq!(goblin.ability_mod(1), 2);
        assert_eq!(goblin.cr_label(), "1/4");
        assert!(!goblin.actions.is_empty());
    }

    #[test]
    fn cr_labels_read_as_fractions() {
        let orc = srd_bestiary().into_iter().find(|m| m.key == "orc").unwrap();
        assert_eq!(orc.cr_label(), "1/2");
    }
}
