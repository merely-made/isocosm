use super::*;
use super::schema::{self, Property, choice, flag, number, object, words};
use crate::ruleset::ars::{Deed, Verb};
use isocosm_system::ars::rules;

fn deed(intent: &str, label: impl Into<String>, why: &str, schema: String, deed: Deed) -> Choice {
    Choice::new(intent, label, why, Action::Ars(deed)).with(schema)
}

pub(super) struct Hand<'a> {
    pub r: &'a records::Records,
    pub sheet: &'a SheetData,
    pub session: &'a cosmograph::Session,
    pub id: u64,
    pub others: Vec<(u64, &'a SheetData)>,
    pub teachers: Vec<u64>,
}

fn pairs<'a>(entries: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<(String, String)> {
    entries.map(|(a, b)| (a.to_owned(), b.to_owned())).collect()
}

impl Hand<'_> {
    fn people(&self, first: Vec<(String, String)>) -> Vec<(String, String)> {
        let mut out = first;
        out.extend(self.others.iter().map(|(id, _)| (id.to_string(), crate::ruleset::character_name(self.session, *id))));
        out
    }

    fn arts(&self, kind: &str) -> Vec<(String, String)> {
        pairs(self.r.arts.iter().filter(|a| a.kind == kind).map(|a| (a.id.as_str(), a.name.as_str())))
    }

    fn aim(&self) -> Vec<Property> {
        let targets = self.people(vec![("self".into(), "Themself".into()), ("none".into(), "No one".into())]);
        let mut out = vec![
            ("target", choice("Target", targets)),
            ("place", words("Or a place")),
            ("aura", number("Aura", -10, 10, 0)),
            ("modifier", number("Other modifier", -30, 30, 0)),
            ("connection", number("Arcane Connection multiplier", 0, 6, 0)),
            ("confidence", number("Confidence Points to spend", 0, 5, 0)),
        ];
        if rules::flagged(self.sheet, "trait:minor-magical-focus") || rules::flagged(self.sheet, "trait:major-magical-focus") {
            out.push(("focus", flag("Magical Focus applies")));
        }
        out
    }

    fn weapons(&self) -> Vec<(String, String)> {
        let source = self.sheet.text(&ars::field("source")).and_then(|id| self.r.creature(id));
        if let Some(creature) = source {
            return creature.attacks.iter().filter(|a| a.attack.is_some() && a.damage.is_some())
                .map(|a| (a.name.clone(), a.name.clone())).collect();
        }
        pairs(self.r.weapons.iter().filter(|w| !w.shield && (matches!(w.id.as_str(), "fist" | "kick")
            || rules::flagged(self.sheet, &format!("weapon:{}", w.id)))).map(|w| (w.id.as_str(), w.name.as_str())))
    }

    pub(super) fn play(&self, out: &mut Vec<Choice>) {
        let r = self.r;
        let sheet = self.sheet;
        let id = self.id;
        let magus = sheet.text(&ars::field("type")) == Some("magus");
        for (key, _) in &sheet.fields {
            let Some(spell) = key.strip_prefix("ars:spell:").and_then(|s| r.spell(s)) else { continue };
            let mut properties = self.aim();
            if spell.ritual {
                properties.push(("vis_art", choice("Vis of", [("form".into(), r.name(&spell.form)),
                    ("technique".into(), r.name(&spell.technique))])));
            }
            properties.push(("vis", number("Pawns of vis", 0, 20, 0)));
            properties.push(("stressed", flag("Stressful casting")));
            let why = if spell.ritual { "A ritual: it spends vis and Fatigue." }
                else { "Formulaic casting against the spell's level; falling short costs Fatigue." };
            out.push(deed(&format!("vtt.ars-cast-{}", spell.id), format!("Cast {}", spell.name), why,
                object(properties, &[]), Deed::of(Verb::Cast, id).about(spell.id.clone())));
        }
        if magus {
            let mut properties = vec![
                ("technique", choice("Technique", self.arts("technique"))),
                ("form", choice("Form", self.arts("form"))),
                ("effect", words("What it does")),
                ("level", number("Level needed", 0, 50, 0)),
                ("fatiguing", flag("Spend Fatigue for more power")),
            ];
            properties.extend(self.aim());
            out.push(deed("vtt.ars-spontaneous", "Spontaneous magic", "Improvise an effect with a Technique and a Form.",
                object(properties, &["technique", "form"]), Deed::of(Verb::Spontaneous, id)));
        }
        let characteristics = pairs(r.characteristics.iter().map(|c| (c.id.as_str(), c.name.as_str())));
        let mut abilities = vec![("none".to_owned(), "No Ability".to_owned())];
        abilities.extend(pairs(r.abilities.iter()
            .filter(|a| a.kind == "general" || sheet.int(&ars::field(&a.id)).unwrap_or(0) > 0)
            .map(|a| (a.id.as_str(), a.name.as_str()))));
        out.push(deed("vtt.ars-roll", "Roll", "A Characteristic, with an Ability if one applies.", object(vec![
            ("characteristic", choice("Characteristic", characteristics)),
            ("ability", choice("Ability", abilities)),
            ("ease", number("Ease Factor, if known", 0, 30, 0)),
            ("stressed", flag("Stress die")),
            ("specialty", flag("Specialty applies")),
            ("confidence", number("Confidence Points to spend", 0, 5, 0)),
            ("modifier", number("Other modifier", -30, 30, 0)),
            ("botch", number("Botch dice", 0, 10, 1)),
        ], &["characteristic"]), Deed::of(Verb::Roll, id)));
        let foes = self.people(Vec::new());
        let weapons = self.weapons();
        if !foes.is_empty() && !weapons.is_empty() {
            out.push(deed("vtt.ars-attack", "Attack", "Attack against defense, then damage against Soak.", object(vec![
                ("weapon", choice("Weapon", weapons)),
                ("target", choice("Target", foes)),
                ("modifier", number("Other modifier", -30, 30, 0)),
                ("confidence", number("Confidence Points to spend", 0, 5, 0)),
                ("botch", number("Botch dice", 0, 10, 1)),
            ], &["weapon", "target"]), Deed::of(Verb::Attack, id)));
        }
        if sheet.int(&ars::field("fatigue_lost")).unwrap_or(0) > 0 {
            out.push(deed("vtt.ars-rest", "Rest", "Recover one Fatigue level.", object(vec![], &[]), Deed::of(Verb::Rest, id)));
        }
        let held = view::wounds(r, sheet);
        if !held.is_empty() {
            let held = held.iter().map(|(w, _)| (w.clone(), w.clone()));
            out.push(deed("vtt.ars-recover", "Roll Wound recovery", "Stamina, care and a stress die.", object(vec![
                ("wound", choice("Wound", held)),
                ("modifier", number("Medicine and care", -20, 30, 0)),
            ], &["wound"]), Deed::of(Verb::Recover, id)));
        }
    }

    pub(super) fn keeping(&self, out: &mut Vec<Choice>) {
        if self.r.weapons.is_empty() {
            return;
        }
        let id = self.id;
        out.push(deed("vtt.ars-arm", "Take up or put away", "Change what this character carries.", object(vec![
            ("weapon", choice("Weapon or shield", pairs(self.r.weapons.iter().map(|w| (w.id.as_str(), w.name.as_str()))))),
        ], &["weapon"]), Deed::of(Verb::Arm, id)));
        let mut armor = vec![("none".to_owned(), "No armour".to_owned())];
        armor.extend(pairs(self.r.armor.iter().map(|a| (a.id.as_str(), a.name.as_str()))));
        out.push(deed("vtt.ars-wear", "Change armour", "", object(vec![
            ("armor", choice("Armour", armor)),
            ("full", flag("Full suit")),
        ], &["armor"]), Deed::of(Verb::Wear, id)));
    }

    pub(super) fn notes(&self, out: &mut Vec<Choice>) {
        out.push(deed("vtt.ars-note", "Write on the sheet", "A Personality Trait, Reputation or piece of equipment.", object(vec![
            ("kind", choice("Kind", [("personality".into(), "Personality Trait".into()),
                ("reputation".into(), "Reputation".into()), ("equipment".into(), "Equipment".into())])),
            ("name", words("Name")),
            ("score", number("Score or count", -6, 10, 1)),
            ("remove", flag("Remove it instead")),
        ], &["kind", "name"]), Deed::of(Verb::Note, self.id)));
    }

    fn subjects(&self, arts: bool) -> Vec<(String, String)> {
        let mut out = pairs(self.r.abilities.iter().map(|a| (a.id.as_str(), a.name.as_str())));
        if arts {
            out.extend(pairs(self.r.arts.iter().map(|a| (a.id.as_str(), a.name.as_str()))));
        }
        out
    }

    pub(super) fn seasons(&self, out: &mut Vec<Choice>, texts: &[String]) {
        let id = self.id;
        let magus = self.sheet.text(&ars::field("type")) == Some("magus");
        let season = "One activity a season; the season passes as downtime.";
        out.push(deed("vtt.ars-practice", "Practise for a season", season,
            object(vec![("subject", choice("Ability", self.subjects(false)))], &["subject"]), Deed::of(Verb::Practice, id)));
        out.push(deed("vtt.ars-exposure", "Work for a season", season,
            object(vec![("subject", choice("Learned by exposure", self.subjects(true)))], &["subject"]), Deed::of(Verb::Expose, id)));
        self.teaching(out, "Offer to teach for a season");
        let teachers: Vec<(String, String)> = self.teachers.iter()
            .map(|id| (id.to_string(), crate::ruleset::character_name(self.session, *id))).collect();
        if !teachers.is_empty() {
            out.push(deed("vtt.ars-train", "Train under a master for a season", season, object(vec![
                ("subject", choice("Ability", self.subjects(false))), ("teacher", choice("Master", teachers.clone())),
            ], &["subject", "teacher"]), Deed::of(Verb::Train, id)));
            out.push(deed("vtt.ars-lesson", "Be taught for a season", season, object(vec![
                ("subject", choice("Art or Ability", self.subjects(true))), ("teacher", choice("Teacher", teachers.clone())),
            ], &["subject", "teacher"]), Deed::of(Verb::Lesson, id)));
        }
        if !magus {
            return;
        }
        out.push(deed("vtt.ars-extract", "Extract vis for a season", season,
            object(vec![("aura", number("Magic aura", 0, 10, 3))], &["aura"]), Deed::of(Verb::Extract, id)));
        let spells = |keep: &dyn Fn(&str) -> bool| pairs(self.r.spells.iter()
            .filter(|s| keep(&s.id) && !rules::flagged(self.sheet, &format!("spell:{}", s.id)))
            .map(|s| (s.id.as_str(), s.name.as_str())));
        if !teachers.is_empty() {
            out.push(deed("vtt.ars-learn", "Learn a spell from a teacher", season, object(vec![
                ("spell", choice("Spell", spells(&|_| true))), ("teacher", choice("Teacher", teachers)),
                ("aura", number("Aura", -10, 10, 0)),
            ], &["spell", "teacher"]), Deed::of(Verb::Learn, id)));
        }
        let written = spells(&|s| texts.iter().any(|t| t == s));
        if !written.is_empty() {
            out.push(deed("vtt.ars-learn-text", "Learn a spell from a laboratory text", season, object(vec![
                ("spell", choice("Spell", written)), ("aura", number("Aura", -10, 10, 0)),
            ], &["spell"]), Deed::of(Verb::LearnText, id)));
        }
    }

    pub(super) fn teaching(&self, out: &mut Vec<Choice>, label: &str) {
        out.push(deed("vtt.ars-teach", label, "Someone else's character may then choose this one as their teacher.",
            object(vec![], &[]), Deed::of(Verb::Teach, self.id)));
    }

    pub(super) fn aging(&self, out: &mut Vec<Choice>) {
        let characteristics = pairs(self.r.characteristics.iter().map(|c| (c.id.as_str(), c.name.as_str())));
        out.push(deed("vtt.ars-aging", "Roll for aging", "Once each winter.", schema::object(vec![
            ("living", number("Living conditions", -2, 2, 0)),
            ("longevity", number("Longevity Ritual bonus", 0, 30, 0)),
            ("characteristic", choice("If a point may go anywhere", characteristics)),
        ], &[]), Deed::of(Verb::Aging, self.id)));
    }
}
