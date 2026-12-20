use super::{draft, program, reckon, sheet::{self, Sheet}};
use crate::directing::interim::boundary::{self, Candidate, Score};
use crate::directing::policy::Leaning;
use crate::{Result, Session, history::Command, schema::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub name: Key,
    pub score: Score,
    pub commands: Vec<Command>,
    pub why_not: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<u128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<Sheet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaning: Option<Leaning>,
}

impl Offer {
    pub fn takeable(&self) -> bool {
        !self.commands.is_empty() && self.why_not.is_none()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    pub tick: Tick,
    pub lineage: Key,
    pub readings: Vec<reckon::Reading>,
    pub program: Option<String>,
    pub offers: Vec<Offer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<u128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<Sheet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaning: Option<Leaning>,
}

impl Review {
    pub fn of(session: &Session, lineage: &str, scoring: Tick) -> Result<Self> {
        Self::of_using(session, lineage, scoring, &mut boundary::score)
    }

    pub fn of_using(session: &Session, lineage: &str, scoring: Tick,
        score: &mut dyn FnMut(&Session, &str, &Candidate, Tick) -> Result<Score>) -> Result<Self> {
        Self::of_draft_using(session, lineage, scoring, None, score)
    }

    pub fn of_draft_using(session: &Session, lineage: &str, scoring: Tick,
        draft: Option<Tick>,
        score: &mut dyn FnMut(&Session, &str, &Candidate, Tick) -> Result<Score>) -> Result<Self> {
        let budget = draft.and_then(|_| draft::budget(session, lineage));
        let mut readings = reckon::readings(&session.sim);
        readings.extend(reckon::neighbours(&session.sim, lineage));
        Ok(Self {
            tick: session.sim.state().tick,
            lineage: lineage.into(),
            readings,
            program: program::digest(&program::program(session, lineage)),
            offers: offers_draft_using(session, lineage, scoring, draft, score)?,
            budget,
            sheet: own_sheet(session, lineage)?,
            leaning: policy_of(session, lineage).map(|p| Leaning::of(&session.sim.genesis().rules, p)),
        })
    }

    pub fn commit(&self, index: usize) -> Option<&[Command]> {
        let offer = self.offers.get(index)?;
        offer.takeable().then_some(offer.commands.as_slice())
    }
}

pub fn offers(session: &Session, lineage: &str, scoring: Tick) -> Result<Vec<Offer>> {
    offers_using(session, lineage, scoring, &mut boundary::score)
}

pub fn offers_using(session: &Session, lineage: &str, scoring: Tick,
    score: &mut dyn FnMut(&Session, &str, &Candidate, Tick) -> Result<Score>) -> Result<Vec<Offer>> {
    offers_draft_using(session, lineage, scoring, None, score)
}

pub fn offers_draft_using(session: &Session, lineage: &str, scoring: Tick,
    draft: Option<Tick>,
    score: &mut dyn FnMut(&Session, &str, &Candidate, Tick) -> Result<Score>) -> Result<Vec<Offer>> {
    let sim = &session.sim;
    let stay = Candidate {
        name: "candidate:stay".into(),
        commands: vec![],
    };
    let standing = score(session, lineage, &stay, scoring)?;
    let mut out = vec![Offer {
        name: stay.name,
        score: standing,
        commands: vec![],
        why_not: None,
        cost: None,
        sheet: None,
        leaning: None,
    }];
    let living = boundary::standing(session, lineage).1 > 0;
    let most = sim.genesis().rules.directing().variants as usize;
    let line = sim.state().lineages.get(lineage);
    let minds = crate::directing::policy::candidates(session, lineage);
    let mut minded = Vec::new();
    for candidate in minds.into_iter().filter(|_| living) {
        let leaning = candidate.commands.iter().find_map(|c| match c {
            Command::Policy { policy, .. } => Some(Leaning::of(&sim.genesis().rules, policy)),
            _ => None,
        });
        minded.push(Offer {
            score: score(session, lineage, &candidate, scoring)?,
            name: candidate.name,
            commands: candidate.commands,
            why_not: None,
            cost: None,
            sheet: None,
            leaning,
        });
    }
    let Some(d) = line.and_then(|l| l.development.as_ref()) else {
        out.extend(minded);
        return Ok(out);
    };
    let budget = draft.and_then(|_| draft::budget(session, lineage));
    let kingdom = line.map_or("", |l| l.kingdom.as_str());
    let eaten = budget.and(draft.zip(line)).map(|(since, l)| draft::eaten_since(l, since));
    let rules = &sim.genesis().rules;
    let sheeted = rules.directing().sheet;
    let lines = &sim.state().lineages;
    let offered = super::revise::offered_borne(session, lineage, d, most, eaten.as_ref());
    for (name, development, costed) in offered {
        let cost = match (budget, costed) {
            (Some(_), true) => Some(draft::cost(rules, kingdom, d, &development)?),
            _ => None,
        };
        let candidate = Candidate {
            name,
            commands: vec![Command::Revise {
                lineage: lineage.into(),
                development: development.clone(),
            }],
        };
        let why_not = match sim.revisable(lineage, &development) {
            Err(why) => Some(why),
            Ok(_) if !living => Some("no body of the line is left".into()),
            Ok(_) => match (cost, budget) {
                (Some(c), Some(b)) if c > b => {
                    Some(format!("costs {c} mg, {} mg over the budget of {b} mg", c - b))
                }
                _ => None,
            },
        };
        let sheet = match sheeted {
            true => Some(sheet::of(rules, lines, lineage, &development)?),
            false => None,
        };
        let score = match why_not {
            None => score(session, lineage, &candidate, scoring)?,
            Some(_) => standing,
        };
        out.push(Offer {
            name: candidate.name,
            score,
            commands: candidate.commands,
            why_not,
            cost,
            sheet,
            leaning: None,
        });
    }
    out.extend(minded);
    Ok(out)
}

fn policy_of<'a>(session: &'a Session, lineage: &str) -> Option<&'a crate::directing::policy::LineagePolicy> {
    session.sim.state().lineages.get(lineage)?.policy.as_ref()
}

fn own_sheet(session: &Session, lineage: &str) -> Result<Option<Sheet>> {
    let sim = &session.sim;
    let rules = &sim.genesis().rules;
    let lines = &sim.state().lineages;
    let d = lines.get(lineage).and_then(|l| l.development.as_ref());
    match (rules.directing().sheet, d) {
        (true, Some(d)) => sheet::of(rules, lines, lineage, d).map(Some),
        _ => Ok(None),
    }
}
