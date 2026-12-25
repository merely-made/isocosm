use super::{FamilyTable, VTT_SECTION};
use isocosm_campaign::CampaignMap;
use isocosm_core::{TileCoord, TokenId};
use isocosm_native::native::{GameBindings, standing};
use isocosm_native::ruleset::State;
use isocosm_views::UiState;
use isonetry::{BoardBinding, NativeTable, lift};

pub(crate) struct TableGround {
    pub(crate) table: NativeTable,
    pub(crate) maps: Vec<CampaignMap>,
    pub(crate) sites: Vec<(String, std::rc::Rc<isocosm_native::native::standing::SiteBoard>)>,
    pub(crate) home: String,
    pub(crate) time: String,
}

impl FamilyTable {
    pub(crate) fn ground(&self, ui: &UiState) -> Result<Option<TableGround>, String> {
        if self.local_invited_peer.is_some() { return Ok(None); }
        self.host.read(|session, sections| {
            let game = sections.get(VTT_SECTION).cloned().unwrap_or_default();
            let bindings = GameBindings::decode(&game)?;
            let Some(home) = lift::home(session, &bindings) else { return Ok(None) };
            let calibrated = State::read(sections)?.and_then(|state| state.cells_per_square);
            if !standing::shows_whole(session, home, calibrated) { return Ok(None); }
            let held = ui.native.table.clone().unwrap_or(NativeTable { version: 1, game: Vec::new(),
                host_participant: self.access.host_participant, peers: self.access.peers.clone(), boards: Vec::new() });
            let (table, maps) = lift::follow(session, game, &self.content.edition.edition, calibrated,
                &lift::Held { table: &held, maps: &ui.campaign_maps, active: ui.active_map.as_deref(), map: &ui.map })?;
            let Some(home) = table.boards.iter().find(|board| board.lifted.as_ref().is_some_and(|l| l.site == home))
                .map(|board| board.map.clone()) else { return Ok(None) };
            let sites = table.boards.iter()
                .filter_map(|board| Some((board.map.clone(), board.lifted.as_ref()?.board(session).ok()?))).collect();
            let micros = u128::from(session.sim.state().tick) * u128::from(session.sim.genesis().rules.tick_microseconds());
            let minutes = micros / 60_000_000;
            let (day, minute) = (minutes / 1_440, minutes % 1_440);
            Ok(Some(TableGround { table, maps, sites, home, time: format!("day {day}, {:02}:{:02}", minute / 60, minute % 60) }))
        })?
    }

    pub(crate) fn move_token(&mut self, board: &BoardBinding, token: TokenId, to: TileCoord) -> Result<(), String> {
        self.host.ensure_confirmed()?;
        let character = board.tokens.iter().find(|held| held.token == token)
            .ok_or("that token is no character of this world")?.character.clone();
        let (actor, cell) = self.host.read(|session, sections| {
            let game = GameBindings::decode(sections.get(VTT_SECTION).map_or(&[][..], Vec::as_slice))?;
            let actor = game.characters().get(&character).ok_or("that character has no admitted body")?.entity;
            Ok::<_, String>((actor, board.destination(session, to)?))
        })??;
        self.endpoint.move_character(actor, cell)?;
        if let Some(wake) = &self.publication_wake { wake(); }
        Ok(())
    }
}
