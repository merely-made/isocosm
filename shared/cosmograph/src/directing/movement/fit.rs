use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Demonstration {
    pub tick: Tick,
    pub member: Id,
    pub choices: Vec<Step>,
    pub chosen: To,
}

impl Demonstration {
    pub fn new(tick: Tick, member: Id, mut choices: Vec<Step>, chosen: To) -> Result<Self> {
        choices.sort_by(|a, b| a.to.cmp(&b.to));
        let demo = Self {
            tick,
            member,
            choices,
            chosen,
        };
        demo.selected()?;
        Ok(demo)
    }

    fn selected(&self) -> Result<&Step> {
        if self.choices.is_empty()
            || self.choices[0].to != To::Stay
            || self.choices.windows(2).any(|w| w[0].to >= w[1].to)
            || self
                .choices
                .iter()
                .any(|step| step.inputs.get(LAST) != Some(&Some(i16::from(step.to == To::Stay))))
        {
            return Err("movement needs distinct, ordered choices including staying".into());
        }
        self.choices
            .iter()
            .find(|s| s.to == self.chosen)
            .ok_or_else(|| "demonstrated step was not offered".into())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub plays: Vec<Demonstration>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Match {
    pub trials: u64,
    pub matched: u64,
    pub chance_millionths: u64,
}

impl Record {
    pub fn digest(&self) -> Key {
        crate::digest(&(VERSION, &self.plays))
    }

    pub fn compare(&self, rule: &MovementRule, seed: u64) -> Result<Match> {
        let mut result = Match::default();
        for demo in &self.plays {
            demo.selected()?;
            result.trials += 1;
            result.matched += u64::from(
                rule.choose(seed, demo.member, demo.tick, &demo.choices)
                    .is_some_and(|s| s.to == demo.chosen),
            );
            result.chance_millionths += 1_000_000 / demo.choices.len() as u64;
        }
        Ok(result)
    }

    pub fn fit(&self, inherited: &MovementRule, settings: &Settings) -> Result<MovementRule> {
        inherited.validate(settings)?;
        let mut rule = inherited.clone();
        let size = 2 * (WIDTH + settings.extensions.len());
        rule.direct.resize(size, 0);
        for h in &mut rule.hidden {
            h.weights.resize(size, 0);
        }
        let prior = i64::from(settings.prior);
        let mut adjustment = vec![0i64; size];
        let mut observations = vec![0i64; size];
        let mut contexts = BTreeMap::new();
        for demo in &self.plays {
            let chosen = demo.selected()?;
            if demo.choices.iter().any(|s| s.inputs.len() > size / 2) {
                return Err("demonstration uses undeclared inputs".into());
            }
            let mut sums = vec![0i64; size];
            let mut counts = vec![0i64; size];
            for other in demo.choices.iter().filter(|s| s.to != demo.chosen) {
                let margin =
                    (UNIT - inherited.score(chosen) + inherited.score(other)).clamp(0, 2 * UNIT);
                for i in 0..size {
                    let delta = chosen.feature(i) - other.feature(i);
                    if delta == 0 {
                        continue;
                    }
                    counts[i] += 1;
                    sums[i] += margin * delta.signum();
                }
            }
            for i in 0..size {
                if counts[i] == 0 {
                    continue;
                }
                observations[i] += 1;
                let change = sums[i] / counts[i];
                adjustment[i] += change;
                if i % 2 == 1 {
                    continue;
                }
                for input in [
                    Input::Reserve,
                    Input::Crowding,
                    Input::Need,
                    Input::Rivals,
                    Input::Kin,
                ] {
                    let Some(value) = demo.choices[0].inputs[input as usize] else {
                        continue;
                    };
                    let entry = contexts.entry((input, i)).or_insert([(0i64, 0i64); 2]);
                    let (sum, n) = &mut entry[usize::from(value > 0)];
                    *sum += change;
                    *n += 1;
                }
            }
        }
        for (i, w) in rule.direct.iter_mut().enumerate() {
            if observations[i] == 0 {
                continue;
            }
            let base = i64::from(*w);
            *w = (base + adjustment[i] / (prior + observations[i])).clamp(-127, 127) as i8;
        }
        for ((input, i), [(absent, n), (present, m)]) in contexts {
            if n == 0 || m == 0 || absent.signum() == present.signum() {
                continue;
            }
            let delta = present / (m + prior) - absent / (n + prior);
            if delta == 0 {
                continue;
            }
            let mut weights = vec![0; size];
            weights[i] = 1;
            let when = Some((input, 1));
            if let Some(unit) = rule
                .hidden
                .iter_mut()
                .find(|u| u.when == when && u.weights == weights && u.bias == 0)
            {
                unit.out = (i64::from(unit.out) + delta).clamp(-127, 127) as i8;
            } else {
                rule.hidden.push(Unit {
                    weights,
                    when,
                    bias: 0,
                    out: delta.clamp(-127, 127) as i8,
                });
            }
        }
        rule.validate(settings)?;
        rule.source = Source::Demonstrated {
            digest: self.digest(),
        };
        Ok(rule)
    }

    pub fn verify(
        &self,
        rule: &MovementRule,
        inherited: &MovementRule,
        settings: &Settings,
    ) -> bool {
        matches!(&rule.source, Source::Demonstrated { digest } if *digest == self.digest())
            && self
                .fit(inherited, settings)
                .is_ok_and(|trained| trained == *rule)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identification {
    pub demonstrations: usize,
    pub trials: u64,
    pub own: u64,
    pub best_other: u64,
    pub founder: u64,
    pub repeated: Option<u64>,
    pub ties: usize,
    pub candidates: usize,
}

impl Record {
    pub fn identify(
        &self,
        seed: u64,
        player: &str,
        rules: &BTreeMap<Key, (usize, MovementRule)>,
        founded: &MovementRule,
        repeated: Option<&MovementRule>,
    ) -> Result<Identification> {
        if rules.len() < 2 || self.plays.is_empty() {
            return Err("identification needs held-out play and at least two players".into());
        }
        let (demonstrations, rule) = rules.get(player).ok_or("player absent from comparison")?;
        let own = self.compare(rule, seed)?;
        let mut best_other = 0;
        let mut ties = 0;
        for (name, (_, other)) in rules {
            if name == player {
                continue;
            }
            let matched = self.compare(other, seed)?.matched;
            best_other = best_other.max(matched);
            ties += usize::from(matched == own.matched);
        }
        Ok(Identification {
            demonstrations: *demonstrations,
            trials: own.trials,
            own: own.matched,
            best_other,
            founder: self.compare(founded, seed)?.matched,
            repeated: repeated
                .map(|r| self.compare(r, seed).map(|m| m.matched))
                .transpose()?,
            ties,
            candidates: rules.len(),
        })
    }
}
