use super::{Action, Deed, State, ars, initiative, pathfinder::play::shield_key, spells::SpellTarget};
use isocosm_campaign::{Inventory, ItemId};
use isocosm_core::TokenId;
use isocosm_system::active_effects::{self as effects, Settled};
use std::collections::{BTreeMap, BTreeSet};

fn swap(id: &mut u32, from: TokenId, to: TokenId) {
    if *id == from.0 {
        *id = to.0;
    }
}

fn passed(trigger: &mut initiative::Trigger, from: TokenId, to: TokenId) {
    swap(&mut trigger.after, from, to);
    if let initiative::Effect::OffGuard { target, .. } = &mut trigger.effect {
        swap(target, from, to);
    }
}

fn moved<V>(held: &mut BTreeMap<TokenId, V>, from: TokenId, to: TokenId) {
    held.remove(&to);
    if let Some(value) = held.remove(&from) {
        held.insert(to, value);
    }
}

fn doubled<V: Clone>(held: &mut BTreeMap<TokenId, V>, from: TokenId, to: TokenId) {
    if let Some(value) = held.get(&from).cloned() {
        held.insert(to, value);
    }
}

fn items(held: Option<&Inventory>) -> BTreeSet<ItemId> {
    held.map(|held| held.items.keys().cloned().collect()).unwrap_or_default()
}

impl Action {
    pub(super) fn lands_on(&self, payload: &[u8]) -> Option<u64> {
        match self {
            Self::GiveItem { actor: body, .. }
            | Self::Heal { target: body, .. }
            | Self::Strike { target: body, .. }
            | Self::Attack { target: body, .. }
            | Self::RuleAttack { target: body, .. }
            | Self::Damage { target: body, .. }
            | Self::OffGuard { target: body, .. }
            | Self::BattleMedicine { target: body, .. }
            | Self::Begin { target: body, .. }
            | Self::Dnd(Deed::Strike { target: body, .. } | Deed::Help { ally: body, .. })
            | Self::CastNative { target: SpellTarget::Creature(body), .. } => Some(*body),
            Self::Ars(_) => {
                ars::Params::read(payload).unwrap_or_default().words("target").parse().ok()
            },
            _ => None,
        }
    }
}

impl State {
    fn awaits(&self, body: TokenId) -> Result<(), String> {
        match &self.pending {
            Some(hit) if [hit.attacker, hit.target].contains(&body.0) => {
                Err("a hit on or by that character is waiting to be settled first".into())
            },
            _ => Ok(()),
        }
    }

    fn pass_place(&mut self, from: TokenId, to: TokenId) {
        if let Some(encounter) = self.encounter.as_mut() {
            for turn in &mut encounter.order {
                swap(&mut turn.token, from, to);
            }
        }
        for event in &mut self.events {
            passed(&mut event.trigger, from, to);
        }
        for entry in &mut self.log {
            if let Action::ScheduleEvent(trigger) = &mut entry.action {
                passed(trigger, from, to);
            }
        }
        for turn in self.turns.values_mut() {
            if let Some(helper) = turn.helper.as_mut() {
                swap(helper, from, to);
            }
        }
    }

    fn copy_items(&mut self, from: TokenId, to: TokenId, unique: &BTreeSet<ItemId>)
        -> Result<BTreeMap<ItemId, ItemId>, String> {
        let mut ids = BTreeMap::new();
        let Some(held) = self.inventories.get(&from).cloned() else { return Ok(ids) };
        let mut fresh = held.clone();
        fresh.items.clear();
        fresh.equipped.clear();
        for (old, mut item) in held.items {
            if unique.contains(&old) || unique.contains(&item.id) {
                continue;
            }
            let id = ItemId(format!("brought:{}", self.next_item));
            self.next_item = self.next_item.checked_add(1).ok_or("item identity overflow")?;
            item.id = id.clone();
            fresh.items.insert(id.clone(), item);
            if let Some(dice) = self.weapon_damage.get(&old).cloned() {
                self.weapon_damage.insert(id.clone(), dice);
            }
            ids.insert(old, id);
        }
        for (slot, old) in held.equipped {
            if let Some(id) = ids.get(&old) {
                fresh.equipped.insert(slot, id.clone());
            }
        }
        self.inventories.insert(to, fresh);
        Ok(ids)
    }

    pub(crate) fn copy_person(&mut self, from: TokenId, to: TokenId, unique: &BTreeSet<ItemId>)
        -> Result<u64, String> {
        self.awaits(from)?;
        doubled(&mut self.sheets, from, to);
        doubled(&mut self.drafts, from, to);
        doubled(&mut self.conditions, from, to);
        doubled(&mut self.turns, from, to);
        let ids = self.copy_items(from, to, unique)?;
        if let Some(sheet) = self.sheets.get_mut(&to) {
            for (old, new) in &ids {
                if let Some(left) = sheet.fields.remove(&shield_key(old)) {
                    sheet.fields.insert(shield_key(new), left);
                }
            }
        }
        let theirs = self.immunities.iter().filter(|held| [held.target, held.healer].contains(&from.0));
        let theirs: Vec<_> = theirs.cloned().collect();
        self.immunities.extend(theirs.into_iter().map(|mut held| {
            swap(&mut held.target, from, to);
            swap(&mut held.healer, from, to);
            held
        }));
        if let Some(covenant) = self.covenant.as_mut() {
            doubled(&mut covenant.studies, from, to);
            doubled(&mut covenant.charter.works, from, to);
            if covenant.charter.members.contains(&from) {
                covenant.charter.members.insert(to);
            }
        }
        self.pass_place(from, to);
        let mut map = self.records();
        let first = effects::copy_creature(&mut map, from, to, &ids)?;
        self.system_data = map.system_data;
        Ok(first)
    }

    pub(crate) fn settle_copy(&mut self, copy: TokenId, to: TokenId, first: u64, kept: bool,
        unique: &BTreeSet<ItemId>) -> Result<(), String> {
        self.awaits(copy)?;
        let theirs = items(self.inventories.get(&copy));
        let own: BTreeSet<ItemId> = items(self.inventories.get(&to)).difference(unique).cloned().collect();
        let mut map = self.records();
        effects::settle_copy(&mut map, &Settled {
            copy, to, first, kept, copy_items: &theirs, items: &own,
        })?;
        self.system_data = map.system_data;
        for id in if kept { &own } else { &theirs } {
            self.weapon_damage.remove(id);
        }
        if kept {
            moved(&mut self.sheets, copy, to);
            moved(&mut self.drafts, copy, to);
            moved(&mut self.conditions, copy, to);
            moved(&mut self.turns, copy, to);
            let mut held = self.inventories.remove(&copy).unwrap_or_default();
            if let Some(before) = self.inventories.remove(&to) {
                let stays = |id: &ItemId| unique.contains(id);
                held.items.extend(before.items.into_iter().filter(|(id, _)| stays(id)));
                for (slot, id) in before.equipped.into_iter().filter(|(_, id)| stays(id)) {
                    held.equipped.entry(slot).or_insert(id);
                }
            }
            self.inventories.insert(to, held);
            self.immunities.retain(|held| held.target != to.0);
            for held in &mut self.immunities {
                swap(&mut held.target, copy, to);
            }
        } else {
            self.sheets.remove(&copy);
            self.drafts.remove(&copy);
            self.conditions.remove(&copy);
            self.turns.remove(&copy);
            self.inventories.remove(&copy);
            self.immunities.retain(|held| held.target != copy.0);
        }
        for held in &mut self.immunities {
            swap(&mut held.healer, copy, to);
        }
        let mut once = Vec::with_capacity(self.immunities.len());
        for held in std::mem::take(&mut self.immunities) {
            if !once.contains(&held) {
                once.push(held);
            }
        }
        self.immunities = once;
        let left = if kept { to } else { copy };
        self.activities.retain(|activity| activity.actor != left.0);
        for activity in &mut self.activities {
            swap(&mut activity.actor, copy, to);
            swap(&mut activity.target, copy, to);
        }
        if let Some(encounter) = self.encounter.as_mut()
            && encounter.turn(copy.0).is_some()
            && let Some(at) = encounter.order.iter().position(|turn| turn.token == to.0)
        {
            encounter.order.remove(at);
            if at < encounter.current {
                encounter.current -= 1;
            }
            if encounter.current >= encounter.order.len() {
                encounter.current = 0;
            }
        }
        if let Some(covenant) = self.covenant.as_mut() {
            if kept {
                moved(&mut covenant.studies, copy, to);
                moved(&mut covenant.charter.works, copy, to);
            }
            covenant.studies.remove(&copy);
            covenant.charter.works.remove(&copy);
            if covenant.charter.members.remove(&copy) && kept {
                covenant.charter.members.insert(to);
            }
        }
        self.pass_place(copy, to);
        Ok(())
    }
}
