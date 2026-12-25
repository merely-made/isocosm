use super::*;

pub fn allows(t: &Trait, kind: &str) -> bool {
    t.types.iter().any(|k| k == kind)
        || (kind == "companion" && !t.automatic && t.kind != "hermetic"
            && t.types.iter().any(|k| k == "grog" || k == "magus"))
}

fn points_of(weight: &str) -> u32 {
    match weight {
        "major" => 3,
        "free" => 0,
        _ => 1,
    }
}

fn label(t: &Trait, flaw: bool) -> String {
    let weight = match t.weight.as_str() {
        "major" => "Major",
        "minor" => "Minor",
        "free" => "Free",
        _ => "Minor or Major",
    };
    format!("{} ({weight} {}{})", t.name, t.kind.replace('-', " "), if flaw { " Flaw" } else { "" })
}

impl Walk<'_> {
    fn pairs(&self) -> Vec<(&'_ Trait, bool)> {
        self.r.virtues.iter().map(|t| (t, false)).chain(self.r.flaws.iter().map(|t| (t, true))).collect()
    }

    fn repeat_refusal(&self, t: &Trait) -> Option<String> {
        let taken = self.build.count_of(&t.id, None);
        (taken > 0 && !t.repeatable && t.target.is_none()).then(|| "already taken".into())
            .or_else(|| t.max.is_some_and(|m| taken >= m).then(|| "taken as often as allowed".into()))
    }

    pub(super) fn house(&mut self) -> Result<(), Stop> {
        let r = self.r;
        let houses = r.houses.iter().map(|h| opt(&h.id, &h.name, &h.summary, None)).collect();
        let house = self.take(Self::slot("house", "house", "House", houses))?;
        let h = r.house(&house).expect("offered");
        self.build.house = Some(house.clone());
        if let Some(benefit) = r.trait_(&h.benefit) {
            let target = match h.targets.as_slice() {
                [] => None,
                targets => {
                    let options = targets.iter()
                        .map(|t| opt(t, format!("{} ({})", benefit.name, r.name(t)), &benefit.summary, None)).collect();
                    Some(self.take(Self::slot("house-benefit", "house-benefit", format!("House {} benefit", h.name), options))?)
                },
            };
            self.build.traits.push(Taken { id: benefit.id.clone(), target, points: 0, flaw: false });
        }
        for (index, pick) in h.picks.iter().enumerate() {
            let options = self.pairs().into_iter()
                .filter(|(t, flaw)| *flaw == pick.flaw && !t.automatic && t.types.iter().any(|k| k == "magus")
                    && (t.weight == pick.weight || t.weight == "either"))
                .filter(|(t, _)| match pick.kind.as_str() {
                    "hermetic" => t.kind == "hermetic",
                    _ => t.kind != "hermetic" && t.kind != "social-status",
                })
                .map(|(t, flaw)| opt(&t.id, label(t, flaw), &t.summary, t.refused.clone().or_else(|| self.repeat_refusal(t))))
                .collect();
            let id = self.take(Self::slot(&format!("house-pick-{index}"), "virtue", pick.title.clone(), options))?;
            let t = r.trait_(&id).expect("offered");
            let target = self.target(t)?;
            self.build.traits.push(Taken { id, target, points: 0, flaw: pick.flaw });
        }
        Ok(())
    }

    fn target(&mut self, t: &Trait) -> Result<Option<String>, Stop> {
        let r = self.r;
        let Some(kind) = t.target.as_deref() else { return Ok(None) };
        let pool: Vec<(&str, &str)> = match kind {
            "ability" => r.abilities.iter().map(|a| (a.id.as_str(), a.name.as_str())).collect(),
            "art" => r.arts.iter().map(|a| (a.id.as_str(), a.name.as_str())).collect(),
            "characteristic" => r.characteristics.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect(),
            _ => r.arts.iter().filter(|a| a.kind == kind).map(|a| (a.id.as_str(), a.name.as_str())).collect(),
        };
        let limit = if kind == "characteristic" { 2 } else { 1 };
        let options = pool.iter().map(|(v, n)| opt(v, *n, "",
            (self.build.count_of(&t.id, Some(v)) >= limit).then(|| "already taken for this".into()))).collect();
        self.take(Self::slot("target", "target", format!("{} for", t.name), options)).map(Some)
    }

    pub(super) fn virtues(&mut self) -> Result<(), Stop> {
        let r = self.r;
        loop {
            let grog = self.build.kind == "grog";
            let limit = r.rules.virtue_points_max;
            let (flaws, virtues) = (self.build.points(true), self.build.points(false));
            let count = |flaw: bool| self.build.traits.iter().filter(|t| t.flaw == flaw && t.points > 0).count() as u32;
            let social = self.build.traits.iter()
                .any(|x| r.trait_(&x.id).is_some_and(|t| t.kind == "social-status" && (!t.automatic || self.build.magus())));
            let standing = self.build.traits.iter()
                .any(|x| r.trait_(&x.id).is_some_and(|t| t.kind == "social-status"));
            let gift = self.build.has("the-gift");
            let mut options = Vec::new();
            let mut open_status = false;
            for (t, flaw) in self.pairs() {
                if t.automatic || !allows(t, &self.build.kind) {
                    continue;
                }
                let least = points_of(&t.weight);
                let refused = t.refused.clone()
                    .or_else(|| self.repeat_refusal(t))
                    .or_else(|| (grog && t.weight == "major").then(|| "grogs take only Minor Virtues and Flaws".into()))
                    .or_else(|| (grog && t.kind == "story").then(|| "grogs take no Story Flaws".into()))
                    .or_else(|| (social && t.kind == "social-status").then(|| "one Social Status only".into()))
                    .or_else(|| (t.kind == "hermetic" && !gift).then(|| "needs the Gift".into()))
                    .or_else(|| (grog && least > 0 && count(flaw) >= r.rules.grog_minor_max)
                        .then(|| format!("grogs take at most {}", r.rules.grog_minor_max)))
                    .or_else(|| (!grog && flaw && flaws + least > limit).then(|| format!("Flaws may not pass {limit} points")))
                    .or_else(|| (!grog && !flaw && virtues + least > limit).then(|| format!("Virtues may not pass {limit} points")));
                open_status |= t.kind == "social-status" && refused.is_none();
                options.push(opt(&t.id, label(t, flaw), &t.summary, refused));
            }
            let over = if grog { count(false) > count(true) } else { virtues > flaws };
            let unranked = !standing && open_status;
            options.push(opt(DONE, "Done with Virtues and Flaws",
                format!("Flaws {flaws} points, Virtues {virtues} points."),
                over.then(|| "Virtues may not outweigh Flaws".into())
                    .or_else(|| unranked.then(|| "choose a Social Status first".into()))));
            let id = self.take(Self::slot("virtue", "virtue", "Virtues and Flaws", options))?;
            if id == DONE {
                return Ok(());
            }
            let flaw = r.flaws.iter().any(|f| f.id == id);
            let t = r.trait_(&id).expect("offered");
            let points = match t.weight.as_str() {
                "either" if !grog => {
                    let spent = if flaw { flaws } else { virtues };
                    let w = self.take(Self::slot("weight", "weight", format!("{} weight", t.name), vec![
                        opt("minor", "Minor (1 point)", "", None),
                        opt("major", "Major (3 points)", "",
                            (spent + 3 > limit).then(|| format!("may not pass {limit} points"))),
                    ]))?;
                    if w == "major" { 3 } else { 1 }
                },
                weight => points_of(weight),
            };
            let target = self.target(t)?;
            self.build.traits.push(Taken { id, target, points, flaw });
        }
    }
}
