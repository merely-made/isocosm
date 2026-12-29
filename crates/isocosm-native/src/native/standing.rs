use cosmograph_host::world::Recorded;
use super::{CharacterPlacement, GameBindings, PlacementWindow, PositionBinding, RecipeBinding,
    characters::founded_recipes, placement::{PlacementGeometry, geometry, matter, record_placement}};
use cosmograph::{Session, hunks::SectionGrid, schema::{Id, Key}};
use isometer_space::{places::{PlaceId, Places, Rules}, volume::Volume};
use std::{collections::{BTreeMap, BTreeSet}, rc::Rc};

#[cfg(test)]
mod tests;

pub const SQUARE_FEET: u64 = 5;
const FOOT: u64 = 304_800;
const LEAST_SQUARES: i64 = 4;
const MOST_SQUARES: i64 = 64;
const WINDOW_DEPTH: i64 = 16;
const LEAST_SHARE: usize = 8;
const HELD_BOARDS: usize = 8;

pub fn grid(session: &Session, site: Id, calibrated: Option<u32>, feet: u64) -> SectionGrid {
    if let Some(fixed) = session.sim.state().sections.get(&site) { return fixed.grid; }
    let unit = session.sim.genesis().world.base_unit_micrometres.max(1);
    let physical = (feet * FOOT + unit / 2) / unit;
    SectionGrid { origin: [0, 0, 0],
        cells_per_square: calibrated.unwrap_or_else(|| u32::try_from(physical).unwrap_or(u32::MAX)).max(1) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Square {
    pub surface: Key,
    pub cover: Option<Key>,
    pub floor: i64,
    pub stand: Option<[i64; 3]>,
}

pub struct SiteBoard {
    pub site: Id,
    pub grid: SectionGrid,
    pub first: [i64; 2],
    pub columns: u32,
    pub rows: u32,
    pub squares: Vec<Square>,
    pub terrain: Key,
    window: PlacementWindow,
    rules: Rules,
    ground: Rc<PlacementGeometry>,
}

impl std::fmt::Debug for SiteBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SiteBoard").field("site", &self.site).field("terrain", &self.terrain).finish_non_exhaustive()
    }
}

#[derive(PartialEq, Eq)]
struct BoardKey { site: Id, terrain: Key, grid: SectionGrid, matter: u64 }

std::thread_local! {
    static BOARDS: std::cell::RefCell<Vec<(BoardKey, Rc<SiteBoard>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn covers(material: &str) -> bool {
    matches!(material, "world:leaf" | "world:willow" | "build:leaves")
}
pub fn trunk(material: &str) -> bool { matches!(material, "world:timber") }
fn roofing(material: &str) -> bool {
    matches!(material, "world:terracotta" | "world:reed" | "build:tile" | "build:thatch")
}

fn square(volume: &Volume, places: &Places, names: &[Key], [x, z]: [i64; 2], reach: i64) -> Square {
    let name = |x, y| volume.material([x, y, z]).and_then(|m| names.get(usize::from(m))).cloned().unwrap_or_default();
    let solid = |x: i64, y: i64| volume.material([x, y, z]).is_some_and(|m| m != volume.materials.air);
    let mut y = (volume.datum..volume.ceiling()).rev().find(|y| solid(x, *y)).unwrap_or(volume.datum);
    let mut under = x;
    let top = name(x, y);
    // A pitched roof and its loft are above the board's walking level.
    // Read the floor below both. Where the wall fills the column, keep
    // the wall instead of giving the square the roof's material.
    if roofing(&top) {
        let roof = y;
        let below = (volume.datum..roof).rev().find(|h| solid(x, *h) && !roofing(&name(x, *h)));
        if let Some(deck) = below {
            y = (volume.datum..deck).find(|h| {
                solid(x, *h) && !solid(x, *h + 1) && places.place_at([x, *h + 1, z]).is_some()
            }).unwrap_or(deck);
        }
    }
    let cover = covers(&top).then_some(top);
    if cover.is_some() {
        let ground = |x: i64| (volume.datum..=y).rev().find(|y| solid(x, *y) && !covers(&name(x, *y)));
        let beside = (0..=reach).find_map(|step| ground(x + step).filter(|y| !trunk(&name(x + step, *y))).map(|y| (x + step, y)));
        (under, y) = beside.unwrap_or((x, y));
    }
    let at = [x, y + 1, z];
    let dry = volume.material([x, y, z]) != Some(volume.materials.water);
    let stand = (cover.is_none() && dry && volume.material(at) == Some(volume.materials.air)
        && places.place_at(at).is_some()).then_some(at);
    Square { surface: name(under, y), cover, floor: y + 1, stand }
}

fn keep_reachable(squares: &mut [Square], columns: usize, step: i64) {
    let mut group = vec![usize::MAX; squares.len()];
    let mut sizes = Vec::new();
    for start in 0..squares.len() {
        if squares[start].stand.is_none() || group[start] != usize::MAX { continue; }
        let (id, mut size, mut stack) = (sizes.len(), 0, vec![start]);
        group[start] = id;
        while let Some(at) = stack.pop() {
            size += 1;
            let col = at % columns;
            let beside = [(col > 0).then(|| at - 1), (col + 1 < columns).then_some(at + 1),
                at.checked_sub(columns), Some(at + columns)];
            for next in beside.into_iter().flatten().filter(|n| *n < squares.len()) {
                if group[next] == usize::MAX && squares[next].stand.is_some()
                    && (squares[next].floor - squares[at].floor).abs() <= step
                { group[next] = id; stack.push(next); }
            }
        }
        sizes.push(size);
    }
    let dry: usize = sizes.iter().sum();
    let largest = sizes.iter().max().copied().unwrap_or(0);
    for (square, id) in squares.iter_mut().zip(group) {
        if id != usize::MAX && sizes[id] < largest && sizes[id] * LEAST_SHARE < dry { square.stand = None; }
    }
}

impl SiteBoard {
    pub fn read(session: &Session, site: Id, calibrated: Option<u32>) -> Result<Option<Rc<Self>>, String> {
        let world = &session.sim.genesis().world;
        let Some(footprint) = world.footprint.as_ref() else { return Ok(None) };
        if session.sim.genesis().rules.skeleton.is_none() { return Ok(None); }
        let grid = grid(session, site, calibrated, SQUARE_FEET);
        let side = i64::from(grid.cells_per_square);
        let extent = i64::try_from(footprint.side).map_err(|_| "site side exceeds the board's range")?;
        let origin = [grid.origin[0].rem_euclid(side), grid.origin[2].rem_euclid(side)];
        let fit = origin.map(|at| (extent - at) / side);
        if fit.iter().any(|n| *n < LEAST_SQUARES) { return Ok(None); }
        let held = fit.map(|n| n.min(MOST_SQUARES));
        let first = [0, 1].map(|k| origin[k] + (fit[k] - held[k]) / 2 * side);
        let terrain = session.sim.terrain_revision();
        let matter = matter(session, site);
        let key = BoardKey { site, terrain: terrain.clone(), grid, matter };
        if let Some(hit) = BOARDS.with_borrow(|held| held.iter().find(|(k, _)| *k == key).map(|(_, b)| b.clone())) {
            return Ok(Some(hit));
        }
        let window = PlacementWindow { min: [0, 0], max: [extent, extent], depth: WINDOW_DEPTH };
        let rules = Rules::default();
        let ground = geometry(session, site, &window, rules)?;
        let materials: Vec<Key> = world.materials.iter().map(|m| m.key.clone()).collect();
        let mut squares = Vec::with_capacity((held[0] * held[1]) as usize);
        for row in 0..held[1] {
            for col in 0..held[0] {
                squares.push(square(&ground.volume, &ground.places, &materials,
                    [first[0] + col * side + side / 2, first[1] + row * side + side / 2], side / 2));
            }
        }
        keep_reachable(&mut squares, held[0] as usize, side / 2);
        let board = Rc::new(Self { site, grid, first, columns: held[0] as u32, rows: held[1] as u32,
            squares, terrain, window, rules, ground });
        BOARDS.with_borrow_mut(|held| { held.insert(0, (key, board.clone())); held.truncate(HELD_BOARDS); });
        Ok(Some(board))
    }

    pub fn tile(&self, at: [i64; 3]) -> Option<[u32; 2]> {
        let side = i64::from(self.grid.cells_per_square);
        let col = u32::try_from((at[0] - self.first[0]).div_euclid(side)).ok()?;
        let row = u32::try_from((at[2] - self.first[1]).div_euclid(side)).ok()?;
        (col < self.columns && row < self.rows).then_some([col, row])
    }

    pub fn square(&self, [col, row]: [u32; 2]) -> Option<&Square> {
        (col < self.columns && row < self.rows)
            .then(|| &self.squares[(row * self.columns + col) as usize])
    }

    pub fn tiles(&self) -> impl Iterator<Item = ([u32; 2], &Square)> {
        self.squares.iter().enumerate()
            .map(|(i, square)| ([i as u32 % self.columns, i as u32 / self.columns], square))
    }

    fn patch(&self, at: [i64; 3]) -> Option<PlaceId> { self.ground.places.place_at(at) }

    fn stand_near(&self, near: [i64; 2], taken: &BTreeSet<[u32; 2]>) -> Option<([u32; 2], [i64; 3])> {
        let apart = |tile: &[u32; 2]| taken.iter()
            .map(|t| t[0].abs_diff(tile[0]).max(t[1].abs_diff(tile[1]))).min().unwrap_or(u32::MAX);
        let distance = |at: &[i64; 3]| (at[0] - near[0]).pow(2) + (at[2] - near[1]).pow(2);
        self.tiles().filter_map(|(tile, square)| Some((tile, square.stand?)))
            .filter(|(tile, _)| apart(tile) > 0)
            .min_by_key(|(tile, at)| (apart(tile) < 2, distance(at), *tile))
    }
}

fn standing(session: &Session, entity: Id) -> Option<Id> {
    let held = session.sim.state().population.get(entity)?;
    (held.alive && held.body.is_some()).then(|| held.resident_site())?
}

fn place(session: &mut Recorded<'_>, board: &SiteBoard, character: &Key, recipe: &RecipeBinding, at: [i64; 3])
    -> Result<PositionBinding, String> {
    let body_revision = session.sim.state().population.get(recipe.entity).ok_or("standing character is absent")?.body_revision;
    record_placement(session, &CharacterPlacement { character: character.clone(), site: board.site,
        patch: board.patch(at).ok_or("standing square has no patch")?, body_revision,
        terrain_revision: board.terrain.clone(), at, window: board.window.clone(), places: board.rules }, recipe)
}

pub fn found(session: &mut Session) -> Result<Vec<u8>, String> {
    let mut game = GameBindings::decode(&[])?;
    for (key, recipe) in founded_recipes(session)? { game.record_character(key, recipe); }
    let waiting: Vec<_> = game.characters().iter().map(|(k, r)| (k.clone(), r.clone())).collect();
    stand(&mut Recorded::new(session), &mut game, waiting, None)?;
    game.validate(session)?;
    game.encode()
}

fn refreshed(session: &Session, position: &PositionBinding) -> Option<PositionBinding> {
    let mut next = position.clone();
    next.placement.terrain_revision = session.sim.terrain_revision();
    next.placement.body_revision = session.sim.state().population.get(position.entity)?.body_revision;
    next.current(session).is_ok().then_some(next)
}

pub fn restand(session: &mut Session, game: Vec<u8>, calibrated: Option<u32>) -> Result<Vec<u8>, String> {
    restand_recorded(&mut Recorded::new(session), game, calibrated)
}

pub(crate) fn restand_recorded(session: &mut Recorded<'_>, game: Vec<u8>, calibrated: Option<u32>)
    -> Result<Vec<u8>, String> {
    let mut held = GameBindings::decode(&game)?;
    let mut waiting = Vec::new();
    let mut changed = false;
    for (key, position) in held.positions().clone() {
        if position.spatial.is_some() || standing(session, position.entity).is_none()
            || position.current(session).is_ok()
            || SiteBoard::read(session, position.placement.site, calibrated)?.is_none() { continue; }
        if let Some(next) = refreshed(session, &position) {
            held.record_position(key, next);
            changed = true;
        } else if let Some(recipe) = held.characters().get(&key) {
            waiting.push((key, recipe.clone()));
        }
    }
    changed |= stand(session, &mut held, waiting, calibrated)?;
    if changed { held.encode() } else { Ok(game) }
}

fn stand(session: &mut Recorded<'_>, game: &mut GameBindings, waiting: Vec<(Key, RecipeBinding)>, calibrated: Option<u32>)
    -> Result<bool, String> {
    let mut placed = false;
    let mut boards = BTreeMap::new();
    for (key, recipe) in waiting {
        let Some(site) = standing(session, recipe.entity) else { continue };
        if let std::collections::btree_map::Entry::Vacant(entry) = boards.entry(site) {
            entry.insert(SiteBoard::read(session, site, calibrated)?);
        }
        let Some(board) = &boards[&site] else { continue };
        let mut taken = BTreeSet::new();
        for (other, p) in game.positions() {
            if *other != key && p.placement.site == site && let Ok(at) = p.current(session) { taken.extend(board.tile(at)); }
        }
        let side = i64::from(board.grid.cells_per_square);
        let centre = [board.first[0] + i64::from(board.columns) * side / 2, board.first[1] + i64::from(board.rows) * side / 2];
        let near = game.positions().get(&key).filter(|p| p.placement.site == site)
            .map_or(centre, |p| [p.placement.at[0], p.placement.at[2]]);
        let kept = board.tile([near[0], 0, near[1]]).filter(|tile| !taken.contains(tile) && game.positions().contains_key(&key))
            .and_then(|tile| board.square(tile)?.stand);
        let Some(at) = kept.or_else(|| board.stand_near(near, &taken).map(|(_, at)| at)) else { continue };
        let position = place(session, board, &key, &recipe, at)?;
        game.record_position(key, position);
        placed = true;
    }
    Ok(placed)
}
