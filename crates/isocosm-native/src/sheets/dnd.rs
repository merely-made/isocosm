use super::{Built, Offers, form, offer, push, sheet_value};
use crate::ruleset::{self, Action, Deed, State, dnd, forms::{self, Form}};
use cosmograph::Session;
use cosmograph_host::endpoint::disclosure::value;
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_campaign::EquipmentSlot;
use isocosm_core::{FieldValue, MapDocument, SheetData, TokenId, table_sheet::{Meter, SheetGroup, SheetLine, SheetView}};
use isocosm_system::active_effects as effects;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Body<'a> {
    pub state: &'a State,
    pub map: &'a MapDocument,
    pub session: &'a Session,
    pub sections: &'a BTreeMap<String, Vec<u8>>,
    pub access: OrdinaryAccess,
    pub id: u64,
    pub token: TokenId,
    pub name: &'a str,
    pub visible: &'a BTreeSet<u64>,
}

fn line(label: impl Into<String>, shown: impl ToString, detail: impl Into<String>, action: Option<String>) -> SheetLine {
    SheetLine { label: label.into(), value: shown.to_string(), detail: detail.into(), action }
}

impl Body<'_> {
    fn gm(&self) -> bool {
        self.access.seat == Seat::Dm
    }

    fn alive(&self) -> bool {
        self.session.sim.state().population.get(self.id).is_some_and(|body| body.alive)
    }

    fn site(&self, id: u64) -> Option<u64> {
        self.session.sim.state().population.get(id).and_then(|body| body.resident_site())
    }

    fn targets(&self) -> Vec<u64> {
        let here = self.site(self.id);
        self.visible.iter().copied().filter(|target| {
            *target != self.id && here.is_some() && self.site(*target) == here
                && ruleset::token(*target).ok().and_then(|t| self.map.sheet(t))
                    .is_some_and(dnd::targetable)
        }).collect()
    }

    fn weapons(&self, built: &mut Built, sheet: &SheetData) -> Result<(), String> {
        let Some(inventory) = self.state.inventories.get(&self.token) else { return Ok(()) };
        let control = ruleset::controls(self.session, self.access, self.id);
        let known = sheet.fields.get("known:dnd5:magic-weapon") == Some(&FieldValue::Bool(true));
        for (item_id, item) in &inventory.items {
            if !self.state.weapon_damage.contains_key(item_id) {
                continue;
            }
            let equipped = inventory.equipped.get(&EquipmentSlot::MainHand) == Some(item_id);
            let change = effects::weapon(self.map, item_id)?;
            let mut offers = Offers::default();
            if control && !dnd::down(sheet) {
                if !equipped {
                    offer(&mut offers, "vtt.weapon-equip", "Wield this weapon", "",
                        Action::Equip { actor: self.id, item: item_id.clone() });
                } else {
                    if known && !change.magical {
                        for rank in 2..=9u8 {
                            if sheet.int(&format!("slot:{rank}")).unwrap_or(0) > 0 {
                                offer(&mut offers, &format!("vtt.weapon-cast-{rank}"),
                                    &format!("Cast Magic Weapon: level {rank} slot"),
                                    "Spend the chosen spell slot and concentrate for up to one hour.",
                                    Action::Cast { actor: self.id, item: item_id.clone(), rank });
                            }
                        }
                    }
                    if dnd::can_attack(self.session, self.access, self.state, self.id) {
                        for target in self.targets() {
                            let name = ruleset::character_name(self.session, target);
                            if self.state.cells_per_square.is_some() {
                                if ruleset::measured_reach(self.state, self.session, self.sections, self.access,
                                    self.id, target).is_ok() {
                                    offer(&mut offers, &format!("vtt.weapon-attack-{target}"),
                                        &format!("Attack {name}"), "", Action::Attack { actor: self.id, target });
                                }
                            } else if self.gm() {
                                offer(&mut offers, &format!("vtt.weapon-rule-attack-{target}"),
                                    &format!("Rule within reach and attack {name}"),
                                    "You rule that the target is within five feet with a clear path.",
                                    Action::RuleAttack { actor: self.id, target });
                            }
                        }
                    }
                }
            }
            push(built, format!("weapon:{}:{}", self.id, item_id.0), &format!("{}: {}", self.name, item.name),
                vec![value("Wielded", equipped), value("Magical", change.magical),
                    value("Magic attack bonus", change.attack_bonus), value("Magic damage bonus", change.damage_bonus)],
                offers);
        }
        Ok(())
    }

    fn attacks(&self, sheet: &SheetData, offers: &mut Offers) -> Vec<SheetLine> {
        let held = self.state.inventories.get(&self.token);
        let measured = self.state.cells_per_square.is_some();
        let may = dnd::can_attack(self.session, self.access, self.state, self.id)
            && !dnd::down(sheet) && (measured || self.gm());
        let targets: Vec<(u64, String)> = if may {
            self.targets().into_iter().map(|t| (t, ruleset::character_name(self.session, t))).collect()
        } else {
            Vec::new()
        };
        dnd::offences(sheet, held).into_iter().enumerate().map(|(index, offence)| {
            let id = format!("{}{index}", forms::ATTACK);
            let action = (!targets.is_empty()).then(|| {
                form(offers, &id, &format!("Attack with {}", offence.name), "",
                    &forms::attack_schema(targets.clone()),
                    Form::Attack { actor: self.id, with: Some(offence.with.clone()), ruled: !measured });
                id.clone()
            });
            line(offence.name.clone(), offence.summary(), "", action)
        }).collect()
    }

    fn check(&self, key: &str, control: bool, sheet: &SheetData, offers: &mut Offers) -> Option<(String, i64, Option<String>)> {
        let (label, bonus) = dnd::check_bonus(sheet, key)?;
        let action = (control && !dnd::down(sheet)).then(|| {
            let id = format!("vtt.check-{key}");
            offer(offers, &id, &format!("{label} check"), "Roll a d20 and add your bonus.",
                Action::Check { actor: self.id, skill: key.into() });
            id
        });
        Some((label, bonus, action))
    }

    fn turn_actions(&self, sheet: &SheetData, offers: &mut Offers) {
        let id = self.id;
        let gm = self.gm();
        let fighting = dnd::combatant(self.state, self.token);
        if gm && fighting.is_some() {
            offer(offers, "vtt.sheet-extra-action", "Give another action", "", Action::Dnd(Deed::ExtraAction(id)));
        }
        if !ruleset::controls(self.session, self.access, id) {
            return;
        }
        let mine = gm || dnd::current(self.state, self.token);
        let rolled = self.state.turns.get(&self.token).is_some_and(|turn| turn.death_save);
        if dnd::dying(sheet) && (fighting.is_none() || mine) && (gm || !rolled) {
            offer(offers, "vtt.death-save", "Death saving throw", "Roll a d20: 10 or higher succeeds.",
                Action::Dnd(Deed::DeathSave(id)));
        }
        if !dnd::down(sheet) {
            form(offers, forms::LEAN, "Roll with advantage or disadvantage", "A check or a saving throw.",
                &forms::lean_schema(), Form::Lean(id));
            let spells = dnd::known(sheet);
            if !spells.is_empty() {
                let choices = spells.into_iter()
                    .map(|spell| (spell.key, format!("{} ({})", spell.name, dnd::level_words(spell.level))));
                form(offers, forms::CAST, "Cast a spell", "The log shows its text; the table decides what happens.",
                    &forms::cast_schema(choices), Form::Cast(id));
            }
        }
        let Some(turn) = fighting else { return };
        if !mine || dnd::down(sheet) || dnd::incapacitated(self.map, self.token).is_some() {
            return;
        }
        if gm || turn.actions > 0 {
            offer(offers, "vtt.turn-dash", "Dash", "Spend your action to move your speed again.",
                Action::Dnd(Deed::Dash(id)));
            offer(offers, "vtt.turn-dodge", "Dodge", "Spend your action; attacks against you have disadvantage.",
                Action::Dnd(Deed::Dodge(id)));
            offer(offers, "vtt.turn-disengage", "Disengage", "Spend your action to leave without opportunity attacks.",
                Action::Dnd(Deed::Disengage(id)));
            let allies: Vec<(u64, String)> = self.visible.iter().copied()
                .filter(|other| *other != id && ruleset::token(*other).ok()
                    .is_some_and(|other| dnd::combatant(self.state, other).is_some()))
                .map(|other| (other, ruleset::character_name(self.session, other)))
                .collect();
            if !allies.is_empty() {
                form(offers, forms::HELP, "Help", "Spend your action to give someone advantage.",
                    &forms::help_schema(allies), Form::Help(id));
            }
        }
        if gm || !self.state.turns.get(&self.token).is_some_and(|turn| turn.bonus_spent) {
            offer(offers, "vtt.turn-bonus", "Use a bonus action", "", Action::Dnd(Deed::Bonus(id)));
        }
        if dnd::has(self.map, self.token, "prone") {
            offer(offers, "vtt.turn-stand", "Stand up", "Costs half your speed.", Action::Dnd(Deed::StandUp(id)));
        }
    }

    fn view(&self, sheet: &SheetData, offers: &mut Offers) -> Result<SheetView, String> {
        let control = ruleset::controls(self.session, self.access, self.id);
        let held = self.state.inventories.get(&self.token);
        let int = |key: &str| sheet.int(key).unwrap_or(0);
        let ac = dnd::armor_class(sheet, held);
        let speed = dnd::speed_feet(sheet);
        let creature = sheet.text("creature").and_then(dnd::monster).map(|m| m.name);
        let kind = creature.unwrap_or_else(|| format!("Level {}", int("level")));
        let mut stats = Vec::new();
        for (key, _) in dnd::ABILITIES {
            if let Some((label, bonus, action)) = self.check(key, control, sheet, offers) {
                stats.push(line(label, format!("{} ({bonus:+})", int(key)), "", action));
            }
        }
        stats.push(line("Armor class", ac, "", None));
        stats.push(line("Proficiency bonus", format!("{:+}", int("prof")), "", None));
        stats.push(line("Speed", format!("{speed} ft"), "", None));
        let attacks = self.attacks(sheet, offers);
        let mut skills = Vec::new();
        for (key, ..) in dnd::SKILLS {
            let trained = sheet.fields.get(&dnd::skill_field(key)) == Some(&FieldValue::Bool(true));
            if let Some((label, bonus, action)) = self.check(key, control, sheet, offers) {
                skills.push(line(label, format!("{bonus:+}"), if trained { "Proficient" } else { "" }, action));
            }
        }
        let mut saves = Vec::new();
        for (key, _) in dnd::ABILITIES {
            let Some((label, bonus)) = dnd::save_bonus(sheet, key) else { continue };
            let action = (control && !dnd::dead(sheet)).then(|| {
                let id = format!("vtt.save-{key}");
                offer(offers, &id, &format!("{label} saving throw"), "Roll a d20 and add your bonus.",
                    Action::Dnd(Deed::Save { actor: self.id, ability: key.into(), lean: Default::default() }));
                id
            });
            let trained = sheet.fields.get(&dnd::save_field(key)) == Some(&FieldValue::Bool(true));
            saves.push(line(label, format!("{bonus:+}"), if trained { "Proficient" } else { "" }, action));
        }
        let mut carried = Vec::new();
        for (index, (item_id, item)) in held.into_iter().flat_map(|inventory| &inventory.items).enumerate() {
            let readied = held.is_some_and(|inventory| inventory.equipped.values().any(|e| e == item_id));
            let gear = dnd::item(&item.template).is_some_and(|i| matches!(i.category.as_str(), "Weapon" | "Armor"));
            let action = (control && !readied && gear).then(|| {
                let id = format!("vtt.equip-{index}");
                offer(offers, &id, &format!("Ready {}", item.name), "",
                    Action::Equip { actor: self.id, item: item_id.clone() });
                id
            });
            let detail = if readied { "Readied" } else { "" };
            carried.push(line(item.name.clone(), format!("x{}", item.quantity), detail, action));
        }
        let mut spells = Vec::new();
        if sheet.fields.get("known:dnd5:magic-weapon") == Some(&FieldValue::Bool(true)) {
            spells.push(line("Magic Weapon", "known", "Cast it from a wielded weapon.", None));
        }
        for spell in [crate::ruleset::spells::Spell::FireBolt, crate::ruleset::spells::Spell::Shatter] {
            if let Some(grant) = crate::ruleset::spells::grant(sheet, spell)
                && let Ok((hit, dc)) = crate::ruleset::spells::stats(sheet, &grant)
            {
                spells.push(line(spell.name(), format!("{hit:+} to hit, save {dc}"), "Cast it from the map.", None));
            }
        }
        for spell in dnd::known(sheet) {
            let shown = dnd::numbers(sheet, &spell.key)
                .map_or_else(String::new, |(hit, dc)| format!("{hit:+} to hit, save {dc}"));
            let detail = format!("{}, {}, {}", dnd::level_words(spell.level), spell.casting_time, spell.range);
            spells.push(line(spell.name, shown, detail, None));
        }
        for rank in dnd::SLOTS {
            let left = int(&format!("slot:{rank}"));
            if left > 0 {
                spells.push(line(format!("Level {rank} spell slots"), left, "", None));
            }
        }
        let groups = [("Attacks", attacks), ("Saving throws", saves), ("Skills", skills), ("Carried", carried), ("Spells", spells)]
            .into_iter()
            .filter(|(_, lines)| !lines.is_empty())
            .map(|(title, lines)| SheetGroup { title: title.into(), lines })
            .collect();
        let mut notes = Vec::new();
        if !self.alive() || dnd::dead(sheet) {
            notes.push("Dead".into());
        } else if dnd::down(sheet) && dnd::character(sheet) {
            notes.push(format!("Unconscious at 0 Hit Points, {}", dnd::health_words(sheet)));
        } else if dnd::down(sheet) {
            notes.push("Down at 0 Hit Points".into());
        }
        let conditions = dnd::labels(self.map, self.token);
        if !conditions.is_empty() {
            notes.push(format!("Conditions: {}", conditions.join(", ")));
        }
        if dnd::combatant(self.state, self.token).is_some() {
            notes.push(format!("This turn: {}", dnd::words(self.state, self.map, self.token)));
        }
        Ok(SheetView {
            body: self.id,
            name: self.name.into(),
            summary: format!("{kind} · AC {ac} · {speed} ft"),
            health: Some(Meter { label: "Hit points".into(), now: int("hp_current"), most: int("hp_max") }),
            stats,
            groups,
            notes,
            changes: Vec::new(),
        })
    }
}

pub(super) fn body(built: &mut Built, body: &Body) -> Result<(), String> {
    let id = body.id;
    let edits = body.gm() && body.alive();
    let control = ruleset::controls(body.session, body.access, id);
    let mut offers = Offers::default();
    let Some(sheet) = body.map.sheet(body.token) else {
        if control || edits {
            form(&mut offers, forms::MAKE, "Make a character", "Level, abilities and the numbers a fight needs.",
                &forms::make_schema(), Form::Make(id));
        }
        if edits {
            form(&mut offers, forms::CREATURE, "Use a creature", "Take statistics and attacks from the bestiary.",
                &forms::creature_schema(), Form::Creature(id));
        }
        push(built, format!("sheet:{id}"), body.name, vec![value("Sheet", "not made yet")], offers);
        return Ok(());
    };
    let view = body.view(sheet, &mut offers)?;
    body.turn_actions(sheet, &mut offers);
    if edits {
        form(&mut offers, forms::CONDITION, "Set a condition", "Put one on or take it off.",
            &forms::condition_schema(), Form::Condition(id));
        form(&mut offers, forms::HURT, "Hurt", "Apply damage and check concentration.", &forms::amount_schema(), Form::Hurt(id));
        form(&mut offers, forms::HEAL, "Heal", "", &forms::amount_schema(), Form::Heal(id));
        form(&mut offers, forms::EDIT, "Edit the sheet", "", &forms::edit_schema(sheet), Form::Edit(id));
        form(&mut offers, forms::ITEM, "Give an item", "", &forms::dnd_item_schema(), Form::Item(id));
        form(&mut offers, forms::TEACH, "Teach a spell", "", &forms::teach_schema(), Form::Teach(id));
        form(&mut offers, forms::CREATURE, "Use a creature", "Replace these statistics with a creature's.",
            &forms::creature_schema(), Form::Creature(id));
    }
    if body.state.encounter.as_ref().and_then(|e| e.current()).is_some_and(|turn| turn.token == body.token.0)
        && (control || body.gm())
    {
        offer(&mut offers, "vtt.end-turn", "End turn", "Pass to the next in initiative order.", Action::EndTurn(id));
    }
    let values = vec![
        value("Hit points", format!("{} of {}", sheet.int("hp_current").unwrap_or(0), sheet.int("hp_max").unwrap_or(0))),
        value("Armor class", view.stats.iter().find(|l| l.label == "Armor class").map_or("", |l| l.value.as_str())),
        sheet_value(&view)?,
    ];
    push(built, format!("sheet:{id}"), body.name, values, offers);
    super::super::edition_controls::sheet(built, id, body.name, sheet, edits);
    body.weapons(built, sheet)
}
