use super::{Act, At, Cause, Chem, ChemId, Control, Cue, Event, Gene, Genetics, Genome, Into, Named, Row, Stage, Urge, When};
use crate::{Result, schema::Key};
use serde::{Deserialize, de::{IntoDeserializer, value::Error}};
use std::sync::OnceLock;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub key: Key,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub by: Vec<Key>,
    #[serde(default)]
    pub wants: Vec<String>,
    #[serde(default)]
    pub(super) rows: Vec<Line>,
}

impl Entry {
    #[must_use]
    pub fn rows(&self) -> usize {
        self.rows.len()
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(super) struct Line {
    produce: Option<Key>,
    when: Option<Key>,
    into: Option<Key>,
    amount: Option<u8>,
    from: Option<Key>,
    daily: bool,
    react: Option<Vec<Key>>,
    gives: Option<Vec<Key>>,
    rate: Option<u8>,
    at: Option<Key>,
    respond: Option<Key>,
    over: Option<u8>,
    under: Option<u8>,
    act: Option<Key>,
    wire: Option<Key>,
    to: Option<Key>,
    weight: Option<i8>,
    lifted: Option<Key>,
    held: Option<Key>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheet {
    entry: Vec<Entry>,
}

pub fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let sheet: Sheet = toml::from_str(include_str!("../../datasheets/genome/rows.toml"))
            .expect("the genome rows parse");
        sheet.entry
    })
}

pub(super) fn entry(key: &str) -> Option<&'static Entry> {
    entries().iter().find(|e| e.key == key)
}

fn named<'de, T: Deserialize<'de>>(name: &'de str) -> Option<T> {
    let source: serde::de::value::StrDeserializer<'de, Error> = name.into_deserializer();
    T::deserialize(source).ok()
}

pub(super) struct Draft<'a> {
    pub genetics: &'a Genetics,
    pub seed: u64,
    pub line: &'a str,
    drawn: Vec<Named>,
    rows: Vec<Row>,
}

impl<'a> Draft<'a> {
    pub fn new(genetics: &'a Genetics, seed: u64, line: &'a str) -> Self {
        Self { genetics, seed, line, drawn: Vec::new(), rows: Vec::new() }
    }

    fn chem(&mut self, name: &str) -> Result<Chem> {
        let g = self.genetics;
        if let Some(own) = name.strip_prefix('$') {
            if let Some(i) = self.drawn.iter().position(|n| n.name == own) {
                return Ok(Chem::Own(i as u8));
            }
            let kind = g.names.get(own).and_then(|k| g.kind_named(k)).ok_or(format!("no kind for the drawn chemical {name}"))?;
            let draw = crate::draw(self.seed, &format!("chemical:{}:{own}", self.line), &[]);
            let at = u8::try_from(self.drawn.len()).map_err(|_| "a genome draws too many chemicals")?;
            self.drawn.push(Named { name: own.into(), id: ChemId::drawn(kind, draw) });
            return Ok(Chem::Own(at));
        }
        if let Some(kind) = name.strip_prefix("any:") {
            return g.kind_named(kind).map(Chem::Any).ok_or(format!("unknown kind of chemical {kind}"));
        }
        g.level(name)
            .map(Chem::Shared)
            .or_else(|| g.world.iter().position(|w| w.name == name).map(|i| Chem::World(i as u8)))
            .ok_or(format!("unknown chemical {name}"))
    }

    fn when(&mut self, name: &str) -> Result<When> {
        if name == "always" {
            return Ok(When::Always);
        }
        if let Some(chem) = name.strip_prefix("taste:") {
            return self.chem(chem).map(When::Taste);
        }
        if let Some(chem) = name.strip_prefix("smell:") {
            return self.chem(chem).map(When::Smell);
        }
        named::<Event>(name).map(When::On).ok_or(format!("unknown event {name}"))
    }

    fn gene(&mut self, line: &Line) -> Result<Gene> {
        let lacks = |what: &str| format!("a row lacks {what}");
        let forms = [line.produce.is_some(), line.react.is_some(), line.respond.is_some(), line.wire.is_some()];
        if forms.iter().filter(|f| **f).count() != 1 {
            return Err("a row is one instruction".into());
        }
        if let Some(what) = &line.produce {
            let when = self.when(line.when.as_deref().ok_or(lacks("when"))?)?;
            let into = named::<Into>(line.into.as_deref().ok_or(lacks("into"))?).ok_or("unknown place to produce into")?;
            return Ok(Gene::Produce {
                what: self.chem(what)?,
                when,
                into,
                amount: line.amount.ok_or(lacks("amount"))?,
                costs: line.from.is_some() || !matches!(into, Into::Body),
                daily: line.daily,
            });
        }
        if let Some(take) = &line.react {
            let gives = line.gives.as_deref().unwrap_or_default();
            let ([a, ..], true) = (&take[..], take.len() <= 2 && gives.len() <= 1) else {
                return Err("a reaction takes one or two chemicals and gives at most one".into());
            };
            return Ok(Gene::React {
                take: [Some(self.chem(a)?), take.get(1).map(|b| self.chem(b)).transpose()?],
                give: gives.first().map(|c| self.chem(c)).transpose()?,
                rate: line.rate.ok_or(lacks("rate"))?,
                at: named::<At>(line.at.as_deref().ok_or(lacks("at"))?).ok_or("unknown place to react")?,
            });
        }
        if let Some(cause) = &line.respond {
            let act = named::<Act>(line.act.as_deref().ok_or(lacks("act"))?).ok_or("unknown act")?;
            let cause = match (line.over, line.under) {
                (Some(n), None) => Cause::Over(self.chem(cause)?, n),
                (None, Some(n)) => Cause::Under(self.chem(cause)?, n),
                (None, None) => Cause::On(named::<Event>(cause).ok_or(format!("unknown event {cause}"))?),
                _ => return Err("a response has one threshold".into()),
            };
            return Ok(Gene::Respond { cause, act });
        }
        let from = line.wire.as_deref().ok_or(lacks("a sense"))?;
        let cue = match from.split_once(':') {
            Some(("inside", chem)) => Cue::Level(self.chem(chem)?),
            Some(("lack", chem)) => Cue::Lack(self.chem(chem)?),
            Some(("smell", chem)) => Cue::Smell(self.chem(chem)?),
            _ if from == "near:moving" => Cue::Near,
            _ => return Err(format!("unknown sense {from}")),
        };
        Ok(Gene::Wire {
            from: cue,
            to: named::<Urge>(line.to.as_deref().ok_or(lacks("a choice"))?).ok_or("unknown choice")?,
            weight: line.weight.ok_or(lacks("weight"))?,
        })
    }

    pub fn add(&mut self, key: &str) -> Result<()> {
        if self.rows.iter().any(|r| r.from == key) {
            return Ok(());
        }
        let Some(entry) = entry(key) else { return Ok(()) };
        for (at, line) in entry.rows.iter().enumerate() {
            let gene = self.gene(line).map_err(|e| format!("{key} {at}: {e}"))?;
            let control = match (&line.lifted, &line.held) {
                (Some(c), None) => Some(Control::Lifted(self.chem(c)?)),
                (None, Some(c)) => Some(Control::Held(self.chem(c)?)),
                (None, None) => None,
                _ => return Err(format!("{key} {at}: a row has one control")),
            };
            self.rows.push(Row { from: key.into(), at: at as u16, copy: 0, stage: Stage::Always, control, steady: 0, gene });
        }
        Ok(())
    }

    pub fn done(self) -> Genome {
        Genome::new(self.drawn, self.rows)
    }
}
