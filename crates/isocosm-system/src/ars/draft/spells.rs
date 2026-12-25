use super::*;
use super::super::{records::Spell, rules::spell_limit};

const STEP: u32 = 5;

impl Walk<'_> {
    fn limit_of(&self, spell: &Spell, rest: i64) -> i64 {
        spell_limit(self.r, spell, |art| i64::from(self.build.art(art)), rest)
    }

    pub(super) fn spells(&mut self) -> Result<(), Stop> {
        let r = self.r;
        let bonus = self.sum(|t| t.spell_levels);
        let mut left = (i64::from(r.rules.apprenticeship_spell_levels) + bonus).max(0) as u32;
        loop {
            let int = self.build.characteristics.get("int").copied().unwrap_or(0);
            let theory = i64::from(self.build.ability("magic-theory"));
            let mut options = Vec::new();
            for s in &r.spells {
                let limit = self.limit_of(s, int + theory);
                let level = if s.general { STEP } else { s.level };
                let shown = if s.general { "General".to_owned() } else { s.level.to_string() };
                let refused = self.build.spells.contains(&s.id).then(|| "already known".to_owned())
                    .or_else(|| (i64::from(level) > limit).then(|| format!("level {level} passes this magus's limit of {limit}")))
                    .or_else(|| (level > left).then(|| format!("{left} levels left")));
                let label = format!("{} ({} {} {shown})", s.name, r.name(&s.technique), r.name(&s.form));
                let summary = format!("{} R: {}, D: {}, T: {}.", s.summary, s.range, s.duration, s.target);
                options.push(opt(&s.id, label, summary, refused));
            }
            if options.iter().all(|o| o.refused.is_some()) && !self.saved_next("spell") {
                return Ok(());
            }
            options.push(opt(DONE, "Done with spells", format!("{left} levels unspent are lost."), None));
            let choice = self.take(Self::slot("spell", "spell", format!("Spells ({left} levels left)"), options))?;
            if choice == DONE {
                return Ok(());
            }
            let s = r.spell(&choice).expect("offered");
            let level = if s.general {
                let most = self.limit_of(s, int + theory).min(i64::from(left)).max(0) as u32;
                let options = (1..=most / STEP).map(|n| n * STEP)
                    .map(|n| opt(&n.to_string(), format!("Level {n}"), "", None)).collect();
                let level: u32 = self.take(Self::slot("spell-level", "spell-level", format!("{} level", s.name), options))?
                    .parse().map_err(|_| Stop::Bad("spell level".into()))?;
                self.build.levels.insert(choice.clone(), level);
                level
            } else {
                s.level
            };
            left = left.saturating_sub(level);
            self.build.spells.push(choice);
        }
    }
}
