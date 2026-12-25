use super::*;
use cosmograph::Execution;
use isocosm_native::founding::{Campaign, NativeWorld, PackSet, Prepared, Setup, default_edition};
use cosmograph_host::founding::{Offered, Purpose};
use std::collections::BTreeMap;

impl HostSession {
    pub fn commit_native_campaign(
        &mut self,
        profile: &cosmograph::Founding,
        record: &GenerationRecord,
        item_owner: Option<TokenId>,
        mode: Execution,
    ) -> Result<Vec<Outbound>, String> {
        self.commit_native_campaign_for(
            profile,
            record,
            item_owner,
            mode,
            Purpose::Head,
            None,
        )
    }

    pub fn commit_native_campaign_for(
        &mut self,
        profile: &cosmograph::Founding,
        record: &GenerationRecord,
        item_owner: Option<TokenId>,
        mode: Execution,
        purpose: Purpose,
        offered: Option<Offered<'_>>,
    ) -> Result<Vec<Outbound>, String> {
        if self.state.native.is_some() { return Err("native campaign already founded".into()); }
        let prepared = Campaign::from_profile_for(profile, record, 16, mode, purpose, offered)
            .map_err(|e| e.to_string())?;
        self.publish_native_founding(prepared, item_owner, true)
    }

    pub fn commit_native_quickstart(
        &mut self, pack: &str, seed: u64, mode: Execution,
    ) -> Result<Vec<Outbound>, String> {
        self.commit_native_quickstart_with_packs(pack, seed, mode, default_edition())
    }

    pub fn commit_native_quickstart_with_packs(
        &mut self, pack: &str, seed: u64, mode: Execution, packs: PackSet,
    ) -> Result<Vec<Outbound>, String> {
        if self.state.native.is_some() { return Err("native campaign already founded".into()); }
        let mut prepared = Campaign::from_quickstart_for(pack, seed, mode, Purpose::Head, None)
            .map_err(|e| e.to_string())?;
        prepared.campaign = prepared.campaign.with_packs(packs).map_err(|e| e.to_string())?;
        self.publish_native_founding(prepared, None, false)
    }

    pub fn commit_native_setup(
        &mut self, setup: &isocosm_native::founding::Setup, expected: &NativeWorld,
        record: &GenerationRecord, item_owner: Option<TokenId>,
    ) -> Result<Vec<Outbound>, String> {
        self.commit_native_setup_for(
            setup,
            expected,
            record,
            item_owner,
            Purpose::Head,
            None,
        )
    }

    pub fn commit_native_setup_for(
        &mut self, setup: &Setup, expected: &NativeWorld,
        record: &GenerationRecord, item_owner: Option<TokenId>,
        purpose: Purpose, offered: Option<Offered<'_>>,
    ) -> Result<Vec<Outbound>, String> {
        self.commit_native_setup_with_packs_for(
            setup, expected, record, item_owner, default_edition(), (purpose, offered),
        )
    }

    pub fn commit_native_setup_with_packs(
        &mut self, setup: &Setup, expected: &NativeWorld,
        record: &GenerationRecord, item_owner: Option<TokenId>, packs: PackSet,
    ) -> Result<Vec<Outbound>, String> {
        self.commit_native_setup_with_packs_for(
            setup, expected, record, item_owner, packs, (Purpose::Head, None),
        )
    }

    pub fn commit_native_setup_with_packs_for(
        &mut self, setup: &Setup, expected: &NativeWorld,
        record: &GenerationRecord, item_owner: Option<TokenId>, packs: PackSet,
        admission: (Purpose, Option<Offered<'_>>),
    ) -> Result<Vec<Outbound>, String> {
        if self.state.native.is_some() { return Err("native campaign already founded".into()); }
        let (purpose, offered) = admission;
        let mut prepared = Campaign::from_setup_for(setup, record, 16, purpose, offered)
            .map_err(|e| e.to_string())?;
        prepared.campaign = prepared.campaign.with_packs(packs).map_err(|e| e.to_string())?;
        if &NativeWorld::from_campaign(&prepared.campaign)? != expected {
            return Err("native founding preview changed before acceptance".into());
        }
        self.publish_native_founding(prepared, item_owner, true)
    }

    fn publish_native_founding(
        &mut self, prepared: Prepared, item_owner: Option<TokenId>, authored_maps: bool,
    ) -> Result<Vec<Outbound>, String> {
        let mut private = self.campaign.clone();
        for secret in prepared.private.secrets() {
            if private.secret(&secret.id).is_some_and(|old| old != secret) {
                return Err(format!("conflicting private campaign secret: {}", secret.id));
            }
            private.insert_secret(secret.clone());
        }
        let campaign = &prepared.campaign;
        let mut boards = campaign.content().lowered_maps().map_err(|e| e.to_string())?;
        let taken = self.state.maps.keys().cloned().chain(boards.iter().map(|map| map.id.clone())).collect();
        let lifted = crate::lift::found(campaign, &taken)?;
        let mut inventories = BTreeMap::new();
        if !campaign.content().rewards.is_empty() {
            let owner = item_owner.ok_or("campaign reward needs a character owner")?;
            let mut inventory = self.state.inventories.get(&owner).cloned().unwrap_or_default();
            for (index, item) in campaign.content().rewards.iter().enumerate() {
                inventory.insert(ItemInstance {
                    id: ItemId::new(format!("campaign.{}.reward.{index}", campaign.content().id)),
                    template: item.template.clone(), name: item.name.clone(), quantity: 1,
                    tags: item.tags.clone(), modifiers: Vec::new(), appearance_layers: Vec::new(), material: None, make: None, condition: None,
                }).map_err(|e| format!("campaign reward is invalid: {e:?}"))?;
            }
            inventories.insert(owner, inventory);
        }
        let mut activate = campaign.content().starting_map.clone();
        let mut founded = campaign.clone();
        let mut table = None;
        if let Some(lifted) = lifted {
            if !authored_maps { boards.clear(); }
            boards.extend(lifted.maps);
            (founded, activate, table) = (lifted.campaign, lifted.home, Some(lifted.table));
        }
        let publication = super::native::NativePublication {
            expected: None, world: NativeWorld::from_campaign(&founded)?,
            boards, inventories, activate: Some(activate), table,
        };
        let out = self.try_commit(GameEvent::NativePublished(publication))?;
        self.campaign = private;
        Ok(out)
    }

    pub fn commit_native_assertions(
        &mut self,
        assertions: &[cosmograph_overlay::vtt::Assertion],
    ) -> Result<Vec<Outbound>, String> {
        let previous = self.state.native.as_ref().ok_or("no native campaign")?;
        let old = previous.load(Execution::Grouped)?;
        let admitted = old.with_contract_assertions(assertions).map_err(|e| e.to_string())?;
        let publication = super::native::NativePublication::update(previous, &admitted)?;
        self.try_commit(GameEvent::NativePublished(publication))
    }
}
