use crate::{Result, schema::Tick};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Climate {
    pub base: i64,
    pub poleward: i64,
    pub lapse: i64,
    pub rise: i64,
    pub season: i64,
    pub weather: i64,
    pub spell: Tick,
    pub centre: i64,
    pub width: i64,
    pub reference: u64,
    pub doubling: i64,
    pub strain: [u32; 2],
    pub thirst: i64,
    pub buffer: i64,
    pub drought: [u32; 2],
    pub shade: i64,
    pub dim: [u32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<i32>,
}

impl Default for Climate {
    fn default() -> Self {
        Self {
            base: 30,
            poleward: 50,
            lapse: 6,
            rise: 512,
            season: 15,
            weather: 4,
            spell: 4_320,
            centre: 20,
            width: 10,
            reference: 100,
            doubling: 2,
            strain: [1, 300],
            thirst: 40,
            buffer: 30,
            drought: [1, 600],
            shade: 250,
            dim: [1, 150_000],
            turn: None,
        }
    }
}

impl Climate {
    pub fn validate(&self) -> Result<()> {
        if self.spell == 0 {
            return Err("a climate's spell must last some ticks".into());
        }
        if self.rise <= 0 {
            return Err("a climate's rise must be some height".into());
        }
        if self.reference == 0 {
            return Err("a climate's reference mass must be some matter".into());
        }
        if self.strain[1] == 0 || self.drought[1] == 0 || self.dim[1] == 0 {
            return Err("a climate's strain, drought and dim need denominators".into());
        }
        if !(0..=100).contains(&self.thirst) || self.buffer < 0 || self.shade < 0 {
            return Err("a climate's thirst must be within 0 to 100, its buffer and shade not below nought".into());
        }
        if self.turn.is_some_and(|bound| bound < 0) {
            return Err("a climate's turn bound cannot be below nought".into());
        }
        if self.width < 0 || self.weather < 0 {
            return Err("a climate's width and weather cannot be below nought".into());
        }
        Ok(())
    }
}
