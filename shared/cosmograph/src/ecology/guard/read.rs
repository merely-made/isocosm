use super::{Guard, SECRETE};
use crate::{
    mosaic::ports::active,
    process::{IntakePort, Strength, Tolerance},
    schema::{Entity, Ledger, PartId},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Ward {
    Armour,
    Spines,
    Toxin,
}

const TENTHS: u64 = 10;
const MOST: u64 = 9;

impl Guard {
    #[must_use]
    pub fn attack(&self, mouth: IntakePort) -> Strength {
        let own = mouth.strength();
        if own.crush == 0 && own.pierce == 0 { Strength { crush: self.bite, ..Strength::NONE } } else { own }
    }

    #[must_use]
    pub fn resisted(&self, prey: &Entity, id: PartId, attack: Strength) -> u64 {
        let Some(armour) = organ(prey, id).map(|(s, held, whole)| scaled(s, held, whole)) else { return 0 };
        let by_crush = attack.crush >= attack.pierce;
        let defence = if by_crush { armour.crush } else { armour.pierce };
        u64::from(defence.saturating_sub(attack.crush.max(attack.pierce))).min(MOST)
    }

    pub fn withhold(taken: &mut Ledger, resisted: u64, luck: u64) -> u64 {
        let before: u64 = taken.values().sum();
        if resisted == 0 || before == 0 {
            return 0;
        }
        for n in taken.values_mut() {
            *n = (*n * (TENTHS - resisted) + luck % TENTHS) / TENTHS;
        }
        taken.retain(|_, n| *n > 0);
        before - taken.values().sum::<u64>()
    }

    #[must_use]
    pub fn spined(&self, prey: &Entity, id: PartId, attack: Strength, body: IntakePort) -> u32 {
        let spine = organ(prey, id).map_or(0, |(s, _, _)| s.spine);
        if spine == 0 || body.tolerates(Tolerance::Spines) || attack.pierce >= spine { 0 } else { self.spine_harm }
    }

    #[must_use]
    pub fn toxic(&self, prey: &Entity, body: IntakePort) -> u32 {
        if body.tolerates(Tolerance::Toxin) {
            return 0;
        }
        let load: u64 = prey
            .living()
            .map(|(_, p)| {
                let exchanges = |port: IntakePort| port.trade_bits() != 0 || port.emitted() != 0 || port.admitted() != 0;
                if p.port.is_some_and(|port| exchanges(port) && port.strength().toxin == 0) {
                    return 0;
                }
                let cells = u64::from(p.cells.get(SECRETE).copied().unwrap_or(0));
                let strength = p.port.map(|port| port.strength().toxin).filter(|s| *s > 0).unwrap_or(self.gland);
                cells * u64::from(strength)
            })
            .sum();
        match load {
            0 => 0,
            load => u32::try_from(load.div_ceil(u64::from(self.dose))).unwrap_or(u32::MAX).clamp(1, self.toxin_cap),
        }
    }
}

fn organ(prey: &Entity, id: PartId) -> Option<(Strength, u32, u32)> {
    let part = prey.parts.get(&id).filter(|_| prey.lives(id))?;
    let port = active(part).filter(|port| !port.is_mouth() && !port.strength().is_none())?;
    let function = crate::mosaic::ports::supporting(port)?;
    let held = part.cells.get(&function).copied().unwrap_or(0);
    Some((port.strength(), held, crate::anatomy::capacity(prey.extent(id)).max(1)))
}

fn scaled(s: Strength, held: u32, whole: u32) -> Strength {
    let by = |n: u8| match n {
        0 => 0,
        n => u8::try_from((u32::from(n) * held.min(whole) / whole).max(1)).unwrap_or(n),
    };
    Strength { crush: by(s.crush), pierce: by(s.pierce), spine: s.spine, toxin: s.toxin }
}
