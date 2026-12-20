use serde::Serialize;
use wing_glyphs::{
    Canon, CorrespondenceMove, Eligibility, GrantOutcome, Journey, Provenance, VariantPolicy,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GlyphGrantOutcome {
    Acquired,
    Recorded,
    Duplicate,
    Rejected(String),
}

pub struct Journal {
    canon: Canon,
    live: Canon,
    journey: Journey,
}

impl Journal {
    pub fn new(canon: Canon, individual: String, thresholds: Vec<u64>) -> Result<Self, String> {
        let journey = Journey::new(individual, &canon, thresholds)?;
        Ok(Self {
            live: canon.clone(),
            canon,
            journey,
        })
    }

    pub fn grant(
        &mut self,
        glyph: &str,
        provenance: Provenance,
        tick: u64,
    ) -> (GlyphGrantOutcome, u64) {
        let revision = self.live.spec().revision;
        let policy = VariantPolicy::RequireOwnedBase;
        let outcome = match self
            .journey
            .grant_at_revision(glyph, provenance, tick, policy, revision)
        {
            Ok(GrantOutcome::Acquired { .. }) => GlyphGrantOutcome::Acquired,
            Ok(GrantOutcome::Recorded { .. }) => GlyphGrantOutcome::Recorded,
            Ok(GrantOutcome::Duplicate { .. }) => GlyphGrantOutcome::Duplicate,
            Err(why) => GlyphGrantOutcome::Rejected(why),
        };
        (outcome, revision)
    }

    pub fn revise(&mut self, revision: u64, seed: u64) -> bool {
        if revision <= self.live.spec().revision {
            return false;
        }
        match self.canon.shuffled(seed, revision) {
            Ok(live) => {
                self.live = live;
                true
            },
            Err(_) => false,
        }
    }

    pub fn canon(&self) -> &Canon {
        &self.canon
    }
    pub fn live_canon(&self) -> &Canon {
        &self.live
    }
    pub fn founding_effect(&self, glyph: &str) -> Option<&str> {
        self.canon.effect(glyph)
    }
    pub fn live_effect(&self, glyph: &str) -> Option<&str> {
        self.live.effect(glyph)
    }
    pub fn moved_bases(&self) -> Vec<CorrespondenceMove> {
        self.canon
            .correspondence_diff(&self.live)
            .unwrap_or_default()
    }
    pub fn journey(&self) -> &Journey {
        &self.journey
    }
    pub fn eligibility(&self) -> Eligibility {
        self.journey.eligibility()
    }
}
