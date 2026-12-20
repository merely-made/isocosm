use crate::identity::SubjectId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use wing_glyphs::{Journey, Provenance};

use cosmograph::effects::Journal;
use crate::{CanonRevisionCause, GameEvent, GameState};

pub use cosmograph::effects::GlyphGrantOutcome;
pub use wing_glyphs::{
    Acquisition, Canon, CanonSpec, CorrespondenceMove, Eligibility, GlyphDefinition, GrantRecord,
    ProvenanceKind,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AcceptedKind {
    VolleyResolved,
    Injured,
    Rested,
    Took,
    ItemAttached,
    MotionAdvanced,
    Moved,
    Died,
}

impl AcceptedKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::VolleyResolved => "volley-resolved",
            Self::Injured => "injured",
            Self::Rested => "rested",
            Self::Took => "took",
            Self::ItemAttached => "item-attached",
            Self::MotionAdvanced => "motion-advanced",
            Self::Moved => "moved",
            Self::Died => "died",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventGrant {
    pub event: AcceptedKind,
    pub glyph: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlyphRules {
    pub canon: CanonSpec,
    pub individual: String,
    pub subject: SubjectId,
    pub unlock_thresholds: Vec<u64>,
    pub grants: Vec<EventGrant>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GlyphEvidence {
    pub index: usize,
    pub tick: u64,
    pub kind: AcceptedKind,
    pub glyph: String,
    pub evidence: String,
    pub outcome: GlyphGrantOutcome,
    pub canon_revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LiveCanon {
    pub revision: u64,
    pub seed: u64,
    pub cause: CanonRevisionCause,
}

pub struct GlyphReading {
    rules: GlyphRules,
    journal: Journal,
    revised: Option<LiveCanon>,
    records: Vec<GlyphEvidence>,
    cursor: usize,
    ended: bool,
}

impl GlyphReading {
    pub fn new(rules: GlyphRules, game: &GameState) -> Result<Self, String> {
        let canon = Canon::new(rules.canon.clone())?;
        if game.bodies().get(rules.subject).is_none() {
            return Err("glyph reading requires an existing bound subject".into());
        }
        if rules.grants.is_empty() || rules.grants.len() > 8 {
            return Err("glyph reading requires one to eight event grant rules".into());
        }
        let mut kinds = BTreeSet::new();
        for rule in &rules.grants {
            if !kinds.insert(rule.event) {
                return Err("glyph reading has duplicate event grant selectors".into());
            }
            if !canon.is_base(&rule.glyph) {
                return Err(format!(
                    "glyph reading requires a known base ID: {}",
                    rule.glyph
                ));
            }
        }
        let journal = Journal::new(
            canon,
            rules.individual.clone(),
            rules.unlock_thresholds.clone(),
        )?;
        let mut reading = Self {
            rules,
            journal,
            revised: None,
            records: Vec::new(),
            cursor: 0,
            ended: false,
        };
        reading.advance(game);
        Ok(reading)
    }

    pub fn advance(&mut self, game: &GameState) {
        if self.ended {
            return;
        }
        let events = game.events();
        let mut index = self.cursor.min(events.len());
        while index < events.len() {
            let event = &events[index];
            if let GameEvent::CanonRevised {
                revision,
                seed,
                cause,
                ..
            } = event
            {
                self.revise(*revision, *seed, cause.clone());
            }
            if let Some((kind, subject)) = accepted(event)
                && subject == self.rules.subject
            {
                if let Some(rule) = self.rules.grants.iter().find(|rule| rule.event == kind) {
                    let glyph = rule.glyph.clone();
                    self.record(index, kind, glyph, tick_of(event));
                }
                if kind == AcceptedKind::Died {
                    self.ended = true;
                    self.cursor = index + 1;
                    return;
                }
            }
            index += 1;
        }
        self.cursor = events.len();
    }

    pub fn rules(&self) -> &GlyphRules {
        &self.rules
    }
    pub fn canon(&self) -> &Canon {
        self.journal.canon()
    }
    pub fn live_canon(&self) -> &Canon {
        self.journal.live_canon()
    }
    pub fn revision(&self) -> Option<&LiveCanon> {
        self.revised.as_ref()
    }
    pub fn founding_effect(&self, glyph: &str) -> Option<&str> {
        self.journal.founding_effect(glyph)
    }
    pub fn live_effect(&self, glyph: &str) -> Option<&str> {
        self.journal.live_effect(glyph)
    }
    pub fn moved_bases(&self) -> Vec<CorrespondenceMove> {
        self.journal.moved_bases()
    }
    pub fn journey(&self) -> &Journey {
        self.journal.journey()
    }
    pub fn records(&self) -> &[GlyphEvidence] {
        &self.records
    }
    pub fn eligibility(&self) -> Eligibility {
        self.journal.eligibility()
    }
    pub fn ended(&self) -> bool {
        self.ended
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn pending(&self, game: &GameState) -> bool {
        !self.ended && self.cursor < game.events().len()
    }

    fn record(&mut self, index: usize, kind: AcceptedKind, glyph: String, tick: u64) {
        let evidence = format!(
            "paredros.session/subject/{}/events/{index}",
            self.rules.subject.0
        );
        let provenance = Provenance {
            kind: ProvenanceKind::Custom(kind.label().to_owned()),
            evidence: evidence.clone(),
            context: Some(format!("subject={}", self.rules.subject.0)),
        };
        let (outcome, canon_revision) = self.journal.grant(&glyph, provenance, tick);
        self.records.push(GlyphEvidence {
            index,
            tick,
            kind,
            glyph,
            evidence,
            outcome,
            canon_revision,
        });
    }

    fn revise(&mut self, revision: u64, seed: u64, cause: CanonRevisionCause) {
        if self.journal.revise(revision, seed) {
            self.revised = Some(LiveCanon {
                revision,
                seed,
                cause,
            });
        }
    }
}

fn accepted(event: &GameEvent) -> Option<(AcceptedKind, SubjectId)> {
    match event {
        GameEvent::VolleyResolved { actor, strikes, .. } if !strikes.is_empty() => {
            Some((AcceptedKind::VolleyResolved, *actor))
        },
        GameEvent::Injured { subject, harm, .. } if *harm > 0 => {
            Some((AcceptedKind::Injured, *subject))
        },
        GameEvent::Rested { subject, .. } => Some((AcceptedKind::Rested, *subject)),
        GameEvent::Took { subject, .. } => Some((AcceptedKind::Took, *subject)),
        GameEvent::ItemAttached { subject, .. } => Some((AcceptedKind::ItemAttached, *subject)),
        GameEvent::MotionAdvanced { subject, .. } => Some((AcceptedKind::MotionAdvanced, *subject)),
        GameEvent::Moved {
            subject, from, to, ..
        } if from != to => Some((AcceptedKind::Moved, *subject)),
        GameEvent::Died { subject, .. } => Some((AcceptedKind::Died, *subject)),
        _ => None,
    }
}

fn tick_of(event: &GameEvent) -> u64 {
    match event {
        GameEvent::AnatomyReconciled { tick, .. }
        | GameEvent::ItemAttached { tick, .. }
        | GameEvent::ItemDetached { tick, .. }
        | GameEvent::ItemReleased { tick, .. }
        | GameEvent::AnatomyAdmitted { tick, .. }
        | GameEvent::Generated { tick, .. }
        | GameEvent::Named { tick, .. }
        | GameEvent::Moved { tick, .. }
        | GameEvent::Held { tick, .. }
        | GameEvent::Observed { tick, .. }
        | GameEvent::Took { tick, .. }
        | GameEvent::Ate { tick, .. }
        | GameEvent::Rested { tick, .. }
        | GameEvent::Injured { tick, .. }
        | GameEvent::Waited { tick, .. }
        | GameEvent::Died { tick, .. }
        | GameEvent::VolleyResolved { tick, .. }
        | GameEvent::MotionAdvanced { tick, .. }
        | GameEvent::MovementProfileConfigured { tick, .. }
        | GameEvent::Dropped { tick, .. }
        | GameEvent::ProjectAct { tick, .. }
        | GameEvent::ProjectCarried { tick, .. }
        | GameEvent::ProjectConsented { tick, .. }
        | GameEvent::StockAct { tick, .. }
        | GameEvent::SpreadActorFounded { tick, .. }
        | GameEvent::AuthoredSpread { tick, .. }
        | GameEvent::CanonRevised { tick, .. } => tick.0,
    }
}
