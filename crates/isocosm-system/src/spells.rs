use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spell {
    pub key: String,
    pub name: String,
    pub level: u8,
    pub school: String,
    pub casting_time: String,
    pub range: String,
    pub components: String,
    pub duration: String,
    pub desc: String,
}

impl Spell {
    pub fn level_label(&self) -> String {
        if self.level == 0 {
            "Cantrip".into()
        } else {
            self.level.to_string()
        }
    }
}

pub fn srd_spells() -> Vec<Spell> {
    crate::items::srd_records("spells")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spells_load_and_read() {
        let s = srd_spells();
        assert!(
            s.len() > 100,
            "vendored spell list should be the full SRD set"
        );
        let fireball = s.iter().find(|s| s.key == "fireball").unwrap();
        assert_eq!(fireball.level, 3);
        assert_eq!(fireball.level_label(), "3");
        let bolt = s.iter().find(|s| s.key == "fire-bolt").unwrap();
        assert_eq!(bolt.level_label(), "Cantrip");
    }
}
