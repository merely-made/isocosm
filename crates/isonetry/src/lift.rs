use crate::native_table::{BoardBinding, NativeTable, TokenCharacter};
use cosmograph::{Session, schema::{Id, Key}};
use cosmograph_overlay::{PlaceHandle, WorldPoint, vtt::Cell};
use isocosm_campaign::{CampaignMap, MapScale};
use isocosm_core::{Facing, MapDocument, SheetData, TileCoord, TileGrid, TileKindId, Token, TokenId};
use isocosm_native::native::{GameBindings, standing::{self, SiteBoard}};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests;

const TREE: &str = "tree";
const PERSON: &str = "knight";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    pub kinds: Vec<String>,
    pub ground: TileGrid<TileKindId>,
    pub props: TileGrid<TileKindId>,
    pub elevation: TileGrid<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lifted {
    pub site: Id,
    pub terrain: Key,
    pub calibrated: Option<u32>,
    pub laid: Laid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Painted { pub ground: bool, pub prop: bool, pub height: bool }

#[derive(Clone, Debug)]
pub struct LiftedMap { pub map: CampaignMap, pub binding: BoardBinding }

impl Laid {
    fn of(document: &MapDocument) -> Self {
        Self { kinds: document.tile_kinds.clone(), ground: document.ground.clone(),
            props: document.props.clone(), elevation: document.elevation.clone() }
    }

    fn kind<'a>(kinds: &'a [String], grid: &TileGrid<TileKindId>, col: u32, row: u32) -> &'a str {
        grid.get(col, row).and_then(|kind| kinds.get(usize::from(kind.0))).map_or("empty", String::as_str)
    }

    pub fn painted(&self, held: &MapDocument, col: u32, row: u32) -> Painted {
        let differs = |laid, now| Self::kind(&self.kinds, laid, col, row) != Self::kind(&held.tile_kinds, now, col, row);
        Painted {
            ground: differs(&self.ground, &held.ground),
            prop: differs(&self.props, &held.props),
            height: held.elevation.get(col, row).is_some_and(|now| self.elevation.get(col, row) != Some(now)),
        }
    }

    fn keep_painted(&self, held: &MapDocument, next: &mut MapDocument) {
        for row in 0..next.ground.height() {
            for col in 0..next.ground.width() {
                let painted = self.painted(held, col, row);
                if painted.ground {
                    let kind = next.intern_tile_kind(Self::kind(&held.tile_kinds, &held.ground, col, row));
                    next.ground.set(col, row, kind);
                }
                if painted.prop {
                    let kind = next.intern_tile_kind(Self::kind(&held.tile_kinds, &held.props, col, row));
                    next.props.set(col, row, kind);
                }
                if let Some(height) = held.elevation.get(col, row).filter(|_| painted.height) {
                    next.elevation.set(col, row, *height);
                }
            }
        }
    }
}

impl Lifted {
    pub fn board(&self, session: &Session) -> Result<std::rc::Rc<SiteBoard>, String> {
        SiteBoard::read(session, self.site, self.calibrated)?.ok_or("lifted site no longer has a board".into())
    }

    pub fn destination(&self, session: &Session, to: TileCoord) -> Result<Cell, String> {
        let board = self.board(session)?;
        let tile = [u32::try_from(to.0), u32::try_from(to.1)];
        let [Ok(col), Ok(row)] = tile else { return Err("destination is outside the board".into()) };
        let square = board.square([col, row]).ok_or("destination is outside the board")?;
        let at = square.stand.ok_or("nobody can stand on that square")?;
        let mut cell = [0; 3];
        for k in 0..3 { cell[k] = i32::try_from(at[k]).map_err(|_| "destination exceeds the table's range")?; }
        Ok(Cell { site: PlaceHandle(self.site), at: WorldPoint(cell) })
    }
}

pub fn tile_kind(material: &str) -> &str {
    match material {
        "world:soil" => "grass",
        "world:rock" => "stone",
        other => other.rsplit(':').next().filter(|name| !name.is_empty()).unwrap_or("empty"),
    }
}

pub fn level_cells(cells_per_square: u32) -> i64 { (i64::from(cells_per_square) * 2 / 5).max(1) }

fn ground(name: &str, board: &SiteBoard) -> MapDocument {
    let mut document = MapDocument::new(name, board.columns, board.rows);
    let base = board.squares.iter().map(|square| square.floor).min().unwrap_or(0);
    let step = level_cells(board.grid.cells_per_square);
    for ([col, row], square) in board.tiles() {
        let ground = document.intern_tile_kind(tile_kind(&square.surface));
        document.ground.set(col, row, ground);
        if square.cover.is_some() {
            let tree = document.intern_tile_kind(TREE);
            document.props.set(col, row, tree);
        }
        document.elevation.set(col, row, u8::try_from((square.floor - base + step / 2) / step).unwrap_or(u8::MAX));
    }
    document
}

fn people(session: &Session, game: &GameBindings, board: &SiteBoard, system: &str, document: &mut MapDocument)
    -> Result<Vec<TokenCharacter>, String> {
    let mut bound = Vec::new();
    for (character, position) in game.positions() {
        if position.placement.site != board.site { continue; }
        let Ok(at) = position.current(session) else { continue };
        let Some([col, row]) = board.tile(at) else { continue };
        let token = TokenId(u32::try_from(position.entity).map_err(|_| "character exceeds the token range")?);
        let at = (col as i32, row as i32);
        match document.token_mut(token) {
            Some(held) => held.at = at,
            None => document.tokens.push(Token { id: token, at, facing: Facing::South, sprite: PERSON.into(), owner: None }),
        }
        if document.sheet(token).is_none() {
            let name = session.sim.state().population.get(position.entity).and_then(|body| body.authored.as_ref())
                .map(|fill| fill.name.trim()).filter(|name| !name.is_empty()).unwrap_or(character);
            let mut sheet = SheetData::new(system);
            sheet.set_text("name", name);
            document.set_sheet(token, sheet);
        }
        if session.sim.state().population.get(position.entity).is_some_and(|body| !body.alive) {
            document.set_defeated(token, true);
        }
        bound.push(TokenCharacter { token, character: character.clone() });
    }
    Ok(bound)
}

fn remove_token(document: &mut MapDocument, token: TokenId) {
    document.tokens.retain(|held| held.id != token);
    document.sheets.remove(&token);
    document.appearances.remove(&token);
    document.defeated.remove(&token);
    document.conditions.remove(&token);
    document.mobility.remove(&token);
    document.turn_counters.remove(&token);
    document.stances.remove(&token);
}

fn sites(session: &Session, game: &GameBindings) -> BTreeSet<Id> {
    let settled: BTreeSet<Id> = game.positions().values().filter(|p| p.current(session).is_ok())
        .map(|p| p.placement.site).collect();
    let beside = settled.iter().filter_map(|id| session.sim.state().sites.get(id))
        .flat_map(|site| site.routes.iter().map(|route| route.to)).collect::<Vec<_>>();
    settled.into_iter().chain(beside).collect()
}

pub fn home(session: &Session, game: &GameBindings) -> Option<Id> {
    let mut counts = BTreeMap::<Id, usize>::new();
    for p in game.positions().values().filter(|p| p.current(session).is_ok()) {
        *counts.entry(p.placement.site).or_default() += 1;
    }
    counts.into_iter().max_by_key(|(id, n)| (*n, std::cmp::Reverse(*id))).map(|(id, _)| id)
}

pub fn lift(session: &Session, game: &GameBindings, system: &str, calibrated: Option<u32>,
    held: &BTreeMap<String, (&MapDocument, &BoardBinding)>) -> Result<Vec<LiftedMap>, String> {
    let bound: BTreeMap<Id, &(&MapDocument, &BoardBinding)> = held.values()
        .filter_map(|board| Some((board.1.lifted.as_ref()?.site, board))).collect();
    let mut out: Vec<LiftedMap> = Vec::new();
    for site in sites(session, game).into_iter().chain(bound.keys().copied()).collect::<BTreeSet<_>>() {
        let prior = bound.get(&site);
        let calibrated = prior.and_then(|(_, b)| b.lifted.as_ref()?.calibrated).or(calibrated);
        let Some(board) = SiteBoard::read(session, site, calibrated)? else { continue };
        let fill = session.sim.state().sites.get(&site).and_then(|held| held.authored.as_ref());
        let name = fill.map(|fill| fill.name.trim()).filter(|name| !name.is_empty())
            .map_or_else(|| format!("Site {site}"), str::to_owned);
        let mut id = prior.map_or_else(|| fill.map_or_else(|| format!("site-{site}"), |fill| fill.key.clone()),
            |(_, b)| b.map.clone());
        if prior.is_none() && (held.contains_key(&id) || out.iter().any(|m| m.map.id == id)) { id = format!("{id}-{site}"); }
        let same = prior.filter(|(document, binding)| binding.lifted.as_ref().is_some_and(|l| l.terrain == board.terrain)
            && document.ground.width() == board.columns && document.ground.height() == board.rows);
        let (mut document, laid) = if let Some((document, binding)) = same {
            ((*document).clone(), binding.lifted.as_ref().map(|l| l.laid.clone()).ok_or("lifted board lost its ground")?)
        } else {
            let mut next = ground(&name, &board);
            let laid = Laid::of(&next);
            if let Some((document, binding)) = prior {
                let sized = document.ground.width() == board.columns && document.ground.height() == board.rows;
                if let Some(lifted) = binding.lifted.as_ref().filter(|_| sized) { lifted.laid.keep_painted(document, &mut next); }
                next.tokens.clone_from(&document.tokens);
                next.sheets.clone_from(&document.sheets);
                next.appearances.clone_from(&document.appearances);
                next.defeated.clone_from(&document.defeated);
                next.conditions.clone_from(&document.conditions);
                next.mobility.clone_from(&document.mobility);
                next.turn_counters.clone_from(&document.turn_counters);
                next.stances.clone_from(&document.stances);
                next.system_data.clone_from(&document.system_data);
                next.name.clone_from(&document.name);
            }
            (next, laid)
        };
        let tokens = people(session, game, &board, system, &mut document)?;
        if let Some((_, binding)) = prior {
            for gone in binding.tokens.iter().filter(|old| !tokens.iter().any(|t| t.token == old.token)) {
                remove_token(&mut document, gone.token);
            }
        }
        out.push(LiftedMap {
            map: CampaignMap { id: id.clone(), scale: MapScale::Local, document, spawn_zones: vec![],
                transitions: vec![], encounter_anchors: vec![] },
            binding: BoardBinding { map: id, ground_digest: String::new(), tokens, cells: vec![],
                lifted: Some(Lifted { site, terrain: board.terrain.clone(), calibrated, laid }) },
        });
    }
    Ok(out)
}

pub struct Held<'a> {
    pub table: &'a NativeTable,
    pub maps: &'a BTreeMap<String, CampaignMap>,
    pub active: Option<&'a str>,
    pub map: &'a MapDocument,
}

pub fn follow(session: &Session, game: Vec<u8>, system: &str, calibrated: Option<u32>, held: &Held<'_>)
    -> Result<(NativeTable, Vec<CampaignMap>), String> {
    let bindings = GameBindings::decode(&game)?;
    let boards: BTreeMap<_, _> = held.table.boards.iter().filter_map(|board| {
        let document = if held.active == Some(board.map.as_str()) { held.map } else { &held.maps.get(&board.map)?.document };
        Some((board.map.clone(), (document, board)))
    }).collect();
    let mut table = held.table.clone();
    table.game = game;
    table.boards.retain(|board| board.lifted.is_none());
    let mut maps = Vec::new();
    for mut board in lift(session, &bindings, system, calibrated, &boards)? {
        if !boards.contains_key(&board.map.id) {
            while held.maps.contains_key(&board.map.id) { board.map.id.push_str("-ground"); }
            board.binding.map.clone_from(&board.map.id);
            maps.push(board.map);
        } else if *boards[&board.map.id].0 != board.map.document {
            let mut map = held.maps.get(&board.map.id).cloned().unwrap_or_else(|| board.map.clone());
            map.document = board.map.document;
            maps.push(map);
        }
        table.boards.push(board.binding);
    }
    Ok((table, maps))
}

pub struct Founded { pub campaign: isocosm_native::founding::Campaign, pub table: NativeTable, pub maps: Vec<CampaignMap>, pub home: String }

pub fn found(campaign: &isocosm_native::founding::Campaign, taken: &BTreeSet<String>) -> Result<Option<Founded>, String> {
    let (campaign, (game, host)) = campaign.with_table_commands(|session| {
        let game = standing::found(session)?;
        let joined = session.command(cosmograph::Command::Join)?;
        let host = joined.strip_prefix("participant:").and_then(|id| id.parse::<Id>().ok())
            .ok_or("native join returned no participant")?;
        Ok((game, host))
    })?;
    let session = campaign.table_session();
    let bindings = GameBindings::decode(&game)?;
    let Some(home) = home(session, &bindings) else { return Ok(None) };
    let system = campaign.content().edition.edition.clone();
    let mut lifted = lift(session, &bindings, &system, None, &BTreeMap::new())?;
    for board in &mut lifted {
        while taken.contains(&board.map.id) { board.map.id.push_str("-ground"); }
        board.binding.map.clone_from(&board.map.id);
    }
    let home = lifted.iter().find(|board| board.binding.lifted.as_ref().is_some_and(|l| l.site == home))
        .map(|board| board.map.id.clone()).ok_or("the settled site was not lifted")?;
    let (maps, boards) = lifted.into_iter().map(|board| (board.map, board.binding)).unzip();
    let table = NativeTable { version: 1, game, host_participant: host, peers: vec![], boards };
    Ok(Some(Founded { campaign, table, maps, home }))
}
