use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clause {
    pub when: Option<(Input, i16)>,
    pub prefer: Input,
    pub weight: i8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Situation {
    pub name: Key,
    pub choices: Vec<Step>,
}

pub type Table = BTreeMap<Key, Vec<(To, i64)>>;

impl MovementRule {
    pub fn written(settings: &Settings, clauses: &[Clause]) -> Result<Self> {
        settings.validate()?;
        let mut rule = Self::founded(settings);
        for clause in clauses {
            let feature = 2 * clause.prefer as usize;
            if clause.when.is_some() {
                let mut weights = vec![0; rule.direct.len()];
                weights[feature] = 1;
                rule.hidden.push(Unit {
                    weights,
                    when: clause.when,
                    bias: 0,
                    out: clause.weight,
                });
            } else {
                rule.direct[feature] = rule.direct[feature]
                    .checked_add(clause.weight)
                    .ok_or("movement preference exceeds the weight range")?;
            }
        }
        rule.source = Source::Edited;
        rule.validate(settings)?;
        Ok(rule)
    }

    pub fn table(&self, situations: &[Situation]) -> Result<Table> {
        let mut out = Table::new();
        for situation in situations {
            let mut scores: Vec<_> = situation
                .choices
                .iter()
                .map(|s| (s.to.clone(), self.score(s)))
                .collect();
            scores.sort_by_key(|(to, score)| (std::cmp::Reverse(*score), to.clone()));
            if out.insert(situation.name.clone(), scores).is_some() {
                return Err("each movement situation needs its own name".into());
            }
        }
        Ok(out)
    }
}
