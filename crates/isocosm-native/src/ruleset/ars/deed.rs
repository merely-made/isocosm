use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verb {
    Template,
    Creature,
    Pick,
    Cast,
    Spontaneous,
    Roll,
    Attack,
    Rest,
    Recover,
    Arm,
    Wear,
    Note,
    Name,
    Member,
    Vis,
    Text,
    Practice,
    Expose,
    Train,
    Lesson,
    Extract,
    Learn,
    LearnText,
    Aging,
    Teach,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deed {
    pub verb: Verb,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<u64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
}

impl Deed {
    pub(crate) fn of(verb: Verb, actor: u64) -> Self {
        Self { verb, actor: Some(actor), about: String::new() }
    }
    pub(crate) fn table(verb: Verb) -> Self {
        Self { verb, actor: None, about: String::new() }
    }
    pub(crate) fn about(mut self, about: impl Into<String>) -> Self {
        self.about = about.into();
        self
    }
}

pub(super) struct Table<'a> {
    pub catalog: &'a records::Catalog,
    pub state: &'a mut State,
    pub map: &'a mut MapDocument,
    pub session: &'a mut Session,
    pub sections: &'a BTreeMap<String, Vec<u8>>,
    pub access: OrdinaryAccess,
    pub rolls: Vec<RollRecord>,
}

impl Table<'_> {
    pub(super) fn records(&self) -> &records::Records {
        &self.catalog.records
    }

    pub(super) fn gm(&self) -> Result<(), String> {
        pathfinder::gm(self.access)
    }

    pub(super) fn mine(&self, actor: u64) -> Result<TokenId, String> {
        frame::authorize(self.session, self.access, actor)
    }

    pub(super) fn actor(&self, deed: &Deed) -> Result<(u64, TokenId), String> {
        let actor = deed.actor.ok_or("choose a character")?;
        Ok((actor, self.mine(actor)?))
    }

    pub(super) fn sheet(&self, id: TokenId) -> Result<&SheetData, String> {
        self.map.sheet(id).ok_or_else(|| "no finished Ars character".to_owned())
    }

    pub(super) fn sheet_mut(&mut self, id: TokenId) -> Result<&mut SheetData, String> {
        self.map.sheets.get_mut(&id).ok_or_else(|| "no finished Ars character".to_owned())
    }

    pub(super) fn able(&self, id: TokenId) -> Result<&SheetData, String> {
        let sheet = self.sheet(id)?;
        if sheet.int(&ars::field("dead")).unwrap_or(0) > 0 {
            return Err("this character is dead".into());
        }
        if rules::incapacitated(self.records(), sheet) {
            return Err("this character is in no state to act".into());
        }
        Ok(sheet)
    }

    pub(super) fn stress(&mut self, botch_dice: u32) -> rules::Die {
        rules::stress_die(&mut self.state.rng, botch_dice)
    }

    pub(super) fn record(&mut self, by: String, expr: String, die: &rules::Die, total: i64) {
        self.rolls.push(RollRecord { by, expr, dice: die.faces.clone(),
            total: i32::try_from(total).unwrap_or(if total < 0 { i32::MIN } else { i32::MAX }) });
    }

    pub(super) fn confidence(&mut self, id: TokenId, spend: i64) -> Result<i64, String> {
        if spend <= 0 {
            return Ok(0);
        }
        let sheet = self.sheet_mut(id)?;
        let (score, points) = rules::confidence_of(sheet);
        if spend > score || spend > points {
            return Err(format!("no more than {} Confidence Points may be spent on this roll", score.min(points)));
        }
        sheet.set_int(ars::field("confidence_points"), points - spend);
        Ok(spend * 3)
    }

    pub(super) fn tire(&mut self, id: TokenId, levels: i64) -> Result<String, String> {
        if levels <= 0 {
            return Ok(String::new());
        }
        let most = i64::try_from(self.records().fatigue.levels.len()).unwrap_or(1) - 1;
        let sheet = self.sheet_mut(id)?;
        let lost = sheet.int(&ars::field("fatigue_lost")).unwrap_or(0);
        let now = (lost + levels).min(most);
        sheet.set_int(ars::field("fatigue_lost"), now);
        let over = lost + levels - now;
        let mut note = format!("; loses {} Fatigue", now - lost);
        if over > 0 {
            let level = match over { 1 => "light", 2 => "medium", 3 => "heavy", _ => "incapacitated" };
            let key = ars::field(&format!("wounds:{level}"));
            sheet.set_int(&key, sheet.int(&key).unwrap_or(0) + 1);
            note.push_str(&format!("; the rest becomes a {level} Wound"));
        }
        Ok(note)
    }

    pub(super) fn hurt(&mut self, target: u64, damage: i64, soak: i64) -> Result<String, String> {
        let id = token(target)?;
        let r = &self.catalog.records;
        let sheet = self.map.sheets.get_mut(&id).ok_or("target has no Ars sheet")?;
        if sheet.int("ars:dead").unwrap_or(0) > 0 {
            return Err("the target is already dead".into());
        }
        let size = sheet.int("ars:size").unwrap_or(0);
        let Some(level) = rules::wound(r, damage - soak, size) else {
            return Ok(format!("{damage} damage against Soak {soak}; no Wound"));
        };
        let name = r.wounds.order[level].clone();
        if name == "dead" {
            sheet.set_int("ars:dead", 1);
            native(self.session, Command::Kill { entity: target })?;
            return Ok(format!("{damage} damage against Soak {soak}; dead, and the body dies"));
        }
        let key = format!("ars:wounds:{name}");
        sheet.set_int(&key, sheet.int(&key).unwrap_or(0) + 1);
        let share = r.wounds.typical_part_share_percent.get(&name).copied().ok_or("Wound share undeclared")?;
        let cells = typical_part_cells(self.session, target, share)?;
        native(self.session, Command::Wound { entity: target, part: None, cells })?;
        Ok(format!("{damage} damage against Soak {soak}; a {name} Wound"))
    }

    pub(super) fn soak(&self, id: TokenId) -> Result<i64, String> {
        Ok(soak_of(self.records(), self.sheet(id)?))
    }

    pub(super) fn name(&self, body: u64) -> String {
        character_name(self.session, body)
    }
}

pub fn soak_of(r: &records::Records, sheet: &SheetData) -> i64 {
    if let Some(total) = sheet.int(&ars::field("soak_total")) {
        return total;
    }
    let armor = sheet.text(&ars::field("armor")).and_then(|id| r.armour(id)).map_or(0, |a| {
        if rules::flagged(sheet, "armor_full") { a.full_protection } else { a.partial_protection }
    });
    sheet.int(&ars::field("sta")).unwrap_or(0) + sheet.int(&ars::field("soak")).unwrap_or(0) + armor
}

pub(super) fn perform(table: &mut Table, deed: &Deed, payload: &[u8]) -> Result<String, String> {
    let params = Params::read(payload)?;
    match deed.verb {
        Verb::Template | Verb::Creature | Verb::Pick | Verb::Arm | Verb::Wear | Verb::Note => {
            people::perform(table, deed, &params)
        },
        Verb::Cast | Verb::Spontaneous => magic::perform(table, deed, &params),
        Verb::Roll | Verb::Attack | Verb::Rest | Verb::Recover => combat::perform(table, deed, &params),
        _ => seasons::perform(table, deed, &params),
    }
}
