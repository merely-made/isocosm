// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Native campaign founding; portable table content stays beside its history.

use isocosm_campaign::CampaignStore;
use crate::native::{ContractError, Reading, Replay, ReplayError};
use cosmograph::{Execution, asserted::{Applied, Assertion}, history::Saved, simulation::Genesis};
pub use cosmograph_host::founding::{Offered, Purpose};
use isocosm_campaign::CampaignDraft;
use serde::{Deserialize, Serialize};
use std::fmt;

mod setup;
pub use setup::{Setup, MaterialProfile};
mod publication;
pub use publication::{NativeCursor, NativeWorld};
mod content;
mod editions;
pub mod subsystems;
mod generation;
mod table;
mod quickstart;
pub use quickstart::quickstart_draft;
pub use content::{Content, TableMetadata};
pub use editions::{PackSet, RuleSelection, default_edition, edition_label, edition_pack, editions, is_default_edition};
#[cfg(feature = "ars-rules")]
pub use isocosm_system::ars::policy::{Options as ArsRuleOptions, RuleKind as ArsRuleKind, target_label};
pub use generation::GenerationOrigin;

/// The VTT's declared vocabulary; other kinds remain the caller's founding
/// choice. A table keeps place notes, so a place can be told (case 1066).
pub fn table_genesis(mut genesis: Genesis) -> Genesis {
    for kind in ["reveal", "narration", "history", "vtt:hook", cosmograph::rules::PLACE_NOTE] {
        genesis.rules.note_kinds.insert(kind.into());
    }
    genesis.rules.telling = Some(cosmograph::rules::Telling { place_notes: true,
        ..genesis.rules.telling.clone().unwrap_or_default() });
    genesis
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoundingError {
    Content(String),
    Native(ReplayError),
}

impl fmt::Display for FoundingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Content(reason) => write!(f, "campaign content: {reason}"),
            Self::Native(reason) => reason.fmt(f),
        }
    }
}
impl std::error::Error for FoundingError {}

/// One native authority plus authored map and table content.
#[derive(Clone, Debug)]
pub struct Campaign {
    replay: Replay,
    content: Content,
    origin: Option<GenerationOrigin>,
}

/// Public save carries the native history once, without a CampaignWorld fold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CampaignSaved {
    pub native: Saved,
    pub content: Content,
    pub origin: Option<GenerationOrigin>,
}

/// Host staging keeps private facts separate from the public campaign save.
#[derive(Clone, Debug)]
pub struct Prepared {
    pub campaign: Campaign,
    pub private: CampaignStore,
}

impl Campaign {
    /// Caller supplies the complete native world; no native rates are selected here.
    pub fn from_draft(
        genesis: Genesis, draft: &CampaignDraft, mode: Execution,
    ) -> Result<Prepared, FoundingError> {
        Self::from_draft_for(genesis, draft, mode, Purpose::Head, None)
    }

    /// Found a campaign under the host's explicit head or bench policy.
    pub fn from_draft_for(
        genesis: Genesis, draft: &CampaignDraft, mode: Execution,
        purpose: Purpose, offered: Option<Offered<'_>>,
    ) -> Result<Prepared, FoundingError> {
        let content = Content::from_draft(draft)?;
        let mut private = CampaignStore::new();
        for secret in &draft.secrets {
            if private.secret(&secret.id).is_some_and(|was| was != secret) {
                return Err(FoundingError::Content(format!("conflicting secret {}", secret.id)));
            }
            private.insert_secret(secret.clone());
        }
        let replay = Replay::from_assertions_for(table_genesis(genesis), draft.world.assertions(),
            mode, purpose, offered)
            .map_err(FoundingError::Native)?;
        Ok(Prepared { campaign: Self { replay, content, origin: None }, private })
    }

    pub fn from_draft_bench(genesis: Genesis, draft: &CampaignDraft, mode: Execution)
        -> Result<Prepared, FoundingError> {
        Self::from_draft_for(genesis, draft, mode, Purpose::Bench, None)
    }

    pub fn load(saved: CampaignSaved, mode: Execution) -> Result<Self, FoundingError> {
        saved.content.validate()?;
        if let Some(origin) = &saved.origin {
            origin.validate()?;
        }
        let replay = Replay::load(saved.native, mode).map_err(FoundingError::Native)?;
        Ok(Self { replay, content: saved.content, origin: saved.origin })
    }

    pub fn save(&self) -> CampaignSaved {
        CampaignSaved { native: self.replay.save(), content: self.content.clone(),
            origin: self.origin.clone() }
    }

    /// Found the campaign under `edition` (case 1029), one of [`editions`],
    /// pinning its bundled pack (case 1067).
    pub fn with_edition(&self, edition: &str) -> Result<Self, FoundingError> {
        let set = PackSet::bundled(edition).map_err(FoundingError::Content)?;
        self.with_packs(set)
    }

    /// Found the campaign on a pack set: an edition and the packs it plays.
    pub fn with_packs(&self, set: PackSet) -> Result<Self, FoundingError> {
        let mut content = self.content.clone();
        content.edition = set;
        content.validate()?;
        Ok(Self { content, ..self.clone() })
    }

    pub fn reading(&self) -> Reading<'_> { self.replay.reading() }
    pub fn content(&self) -> &Content { &self.content }
    pub fn origin(&self) -> Option<&GenerationOrigin> { self.origin.as_ref() }

    pub fn with_assertions(&self, assertions: &[Assertion]) -> Result<Self, ReplayError> {
        let replay = self.replay.with_assertions(assertions)?;
        Ok(Self { replay, ..self.clone() })
    }

    pub fn with_contract_assertions(
        &self, assertions: &[cosmograph_overlay::vtt::Assertion],
    ) -> Result<Self, ContractError> {
        let replay = self.replay.with_contract_assertions(assertions)?;
        Ok(Self { replay, ..self.clone() })
    }

    /// Native admission; table metadata grants no control.
    pub fn with_commands(
        &self, commands: &[cosmograph::Command], ticks: cosmograph::schema::Tick,
    ) -> Result<Self, ReplayError> {
        let replay = self.replay.with_commands(commands, ticks)?;
        Ok(Self { replay, ..self.clone() })
    }

    /// Explicit forced acceptance; ordinary pack requirements remain host decisions.
    pub fn force_pack(&self, applied: Applied) -> Result<Self, ReplayError> {
        self.with_assertions(&[Assertion::PackForced(applied)])
    }
}
