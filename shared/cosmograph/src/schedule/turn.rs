use crate::{rules::Process, schema::{Key, Tick}};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Turns(BTreeMap<(Key, i32), Vec<Key>>);

impl Turns {
    pub(crate) fn of<'a>(processes: impl Iterator<Item = &'a Process>) -> Self {
        let mut groups: BTreeMap<(Key, i32), Vec<Key>> = BTreeMap::new();
        for p in processes {
            if let Some(group) = &p.turn {
                groups.entry((group.clone(), p.priority)).or_default().push(p.id.clone());
            }
        }
        for members in groups.values_mut() {
            members.sort();
        }
        Self(groups)
    }

    pub(crate) fn rank(&self, p: &Process, due: Tick) -> u64 {
        let Some(group) = &p.turn else { return 0; };
        let Some(members) = self.0.get(&(group.clone(), p.priority)) else { return 0; };
        let n = members.len() as u64;
        let at = members.iter().position(|m| *m == p.id).unwrap_or(0) as u64;
        let occasion = due / p.period.unwrap_or(1).max(1);
        (at + occasion) % n.max(1)
    }
}
