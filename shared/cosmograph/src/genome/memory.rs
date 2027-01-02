use super::{Genetics, Vitals};
use serde::{Deserialize, Serialize};

const RECENT: usize = 4;
const LEAST: u8 = 12;
const KEPT: u32 = 217;
const SAME: u32 = 192;
pub(super) const LIKE: u32 = 64;
const PENNIES: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taste {
    pub smell: u16,
    pub left: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    pub smell: u16,
    pub worth: i16,
}

pub(super) fn likeness(a: u16, b: u16) -> u32 {
    match (a | b).count_ones() {
        0 => 0,
        all => (a & b).count_ones() * 256 / all,
    }
}

impl Vitals {
    pub(crate) fn taste(&mut self, smell: u16) {
        if smell == 0 {
            return;
        }
        match self.recent.iter_mut().find(|t| t.smell == smell) {
            Some(taste) => taste.left = u8::MAX,
            None => {
                self.recent.push(Taste { smell, left: u8::MAX });
                if self.recent.len() > RECENT {
                    let least = (0..self.recent.len()).min_by_key(|&i| self.recent[i].left).unwrap_or(0);
                    self.recent.remove(least);
                }
            },
        }
    }

    pub(super) fn fade_tastes(&mut self) {
        for t in &mut self.recent {
            t.left = (u32::from(t.left) * KEPT / 256) as u8;
        }
        self.recent.retain(|t| t.left >= LEAST);
    }

    pub(super) fn credit(&mut self, g: &Genetics, amount: i32) {
        let all: i32 = self.recent.iter().map(|t| i32::from(t.left)).sum();
        let Some(strongest) = self.recent.iter().map(|t| i32::from(t.left)).max() else { return };
        let credit = amount * PENNIES * strongest / 255;
        for i in 0..self.recent.len() {
            let Taste { smell, left } = self.recent[i];
            let worth = credit * i32::from(left) / all.max(1);
            if worth != 0 {
                self.learn(g, smell, worth);
            }
        }
    }

    fn learn(&mut self, g: &Genetics, smell: u16, worth: i32) {
        let bound = i32::from(g.bound);
        let near = (0..self.memories.len())
            .map(|i| (likeness(self.memories[i].smell, smell), i))
            .filter(|(like, _)| *like >= SAME)
            .max_by_key(|&(like, i)| (like, std::cmp::Reverse(i)));
        if let Some((_, i)) = near {
            let held = &mut self.memories[i].worth;
            *held = (i32::from(*held) + worth).clamp(-bound, bound) as i16;
            if *held == 0 {
                self.memories.remove(i);
            }
            return;
        }
        self.memories.push(Memory { smell, worth: worth.clamp(-bound, bound) as i16 });
        if self.memories.len() > usize::from(g.memories) {
            let least = (0..self.memories.len()).min_by_key(|&i| self.memories[i].worth.unsigned_abs()).unwrap_or(0);
            self.memories.remove(least);
        }
    }

    #[must_use]
    pub fn worth(&self, smell: u16) -> i32 {
        let (mut all, mut of) = (0i64, 0i64);
        let mut most = 0u32;
        for m in &self.memories {
            let like = likeness(m.smell, smell);
            if like < LIKE {
                continue;
            }
            let weight = i64::from(like * like);
            all += i64::from(m.worth) * weight;
            of += weight;
            most = most.max(like);
        }
        if of == 0 { 0 } else { (all / of * i64::from(most) / 256) as i32 }
    }

    pub(crate) fn refuses(&self, g: &Genetics, smell: u16, fuel: u8) -> u32 {
        let worth = self.worth(smell);
        if worth >= 0 {
            return 0;
        }
        let share = worth.unsigned_abs() * 240 / u32::from(g.bound.unsigned_abs()).max(1);
        share.min(240) * (64 + u32::from(fuel).min(192)) / 256
    }
}
