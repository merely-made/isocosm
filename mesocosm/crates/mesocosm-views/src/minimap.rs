pub(crate) mod bands;
use std::collections::{BTreeMap, BTreeSet};

use cosmograph::schema::{Id, Key};
use cosmograph::simulation::Simulation;
use sceno::{
    Arrangement, Footprint, Hulls, Placement, Rect, Representation, Scene, Score, ScoreItem, Size2,
    SourceRef, Vec2,
};
use sprigging::ColorF;

pub const MINIMAP_ADAPTER: &str = "mesocosm";

const EXTENT: f32 = 64.0;

pub fn site_points(sim: &Simulation) -> BTreeMap<Id, Vec2> {
    let sites = &sim.state().sites;
    let laid: BTreeMap<Id, [u32; 2]> = sites
        .keys()
        .filter_map(|id| cosmograph::map::position(sim.genesis(), *id).map(|at| (*id, at)))
        .collect();
    if laid.len() == sites.len() && !laid.is_empty() {
        let across = |k: usize| laid.values().map(|at| at[k]).max().unwrap_or(0) as f32 + 1.0;
        let (w, h) = (across(0), across(1));
        let step = (EXTENT * 2.0) / w.max(h);
        return laid
            .into_iter()
            .map(|(id, [c, r])| {
                let x = (c as f32 + 0.5) * step - step * w / 2.0;
                let y = (r as f32 + 0.5) * step - step * h / 2.0;
                (id, Vec2::new(x, y))
            })
            .collect();
    }
    let n = sites.len().max(1) as f32;
    sites
        .keys()
        .enumerate()
        .map(|(i, id)| {
            let a = std::f32::consts::TAU * i as f32 / n;
            (*id, Vec2::new(a.cos() * EXTENT * 0.7, a.sin() * EXTENT * 0.7))
        })
        .collect()
}

pub fn minimap_score(sim: &Simulation) -> Score {
    let points = site_points(sim).into_iter().collect::<Vec<_>>();
    if let Some(grid) = sim.genesis().grid()
        && u64::from(grid.width) * u64::from(grid.height) == points.len() as u64
        && !points.is_empty()
    {
        let scale = EXTENT / grid.width.max(grid.height) as f32;
        return score_in(&points, grid.width as f32 * scale, grid.height as f32 * scale);
    }
    minimap_score_of(&points)
}

pub fn minimap_score_of(points: &[(Id, Vec2)]) -> Score {
    score_in(points, EXTENT, EXTENT)
}

fn score_in(points: &[(Id, Vec2)], half_width: f32, half_height: f32) -> Score {
    let mut score = Score::new(Arrangement::Hulls(Hulls {
        origin: Vec2::ZERO,
        units_per_coordinate: 1.0,
        invert_y: false,
        bounds: Rect::new(Vec2::new(-half_width, -half_height), Size2::new(half_width * 2.0, half_height * 2.0)),
    }));
    for (id, at) in points.iter().copied() {
        score.items.push(ScoreItem {
            source: SourceRef::new(MINIMAP_ADAPTER, format!("site:{id}")),
            ordinal: id as u32,
            footprint: Footprint::Point,
            representation: Representation::Glyph,
            placement: Placement::Coordinate(at),
            layer: 0,
            visible: true,
            axis: None,
            embedding: None,
            weight: None,
        });
    }
    score
}

pub fn minimap_scene(sim: &Simulation) -> Scene {
    scenomise::solve(&minimap_score(sim))
}

pub fn dominant_lineages(sim: &Simulation) -> BTreeMap<Id, Option<Key>> {
    let s = sim.state();
    let mut count: BTreeMap<(Id, Key), u64> = BTreeMap::new();
    for group in s.population.groups.values().filter(|g| g.entity.alive) {
        let e = &group.entity;
        if let Some(site) = e.resident_site() {
            *count.entry((site, e.lineage.clone())).or_default() += group.count;
        }
    }
    let mut holders: BTreeMap<Id, Option<Key>> = s.sites.keys().map(|id| (*id, None)).collect();
    let mut best: BTreeMap<Id, u64> = BTreeMap::new();
    for ((site, lineage), n) in count {
        if n > best.get(&site).copied().unwrap_or(0) {
            best.insert(site, n);
            holders.insert(site, Some(lineage));
        }
    }
    holders
}

pub fn lineage_tint(lineage: &str) -> ColorF {
    let n = lineage.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    let hue = (n % 360) as f32 * 137.507_77 % 360.0;
    let (r, g, b) = hsl(hue, 0.45, 0.55);
    ColorF::new(r, g, b, 1.0)
}

fn hsl(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h as u32 {
        0..60 => (c, x, 0.0),
        60..120 => (x, c, 0.0),
        120..180 => (0.0, c, x),
        180..240 => (0.0, x, c),
        240..300 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (r + m, g + m, b + m)
}

pub fn minimap_leaf(sim: &Simulation, played: Option<Id>) -> crate::leaf::MinimapLeaf {
    minimap_leaf_holding(sim, played, &[])
}

pub fn hold_marks(sim: &Simulation, surfaces: &[Key]) -> Vec<crate::leaf::HoldMark> {
    let holds = crate::held_map::site_holds(sim, surfaces);
    let points = site_points(sim);
    let peak_land = holds.values().map(|h| h.land).max().unwrap_or(0);
    let peak_hosts = holds.values().map(|h| h.hosts).max().unwrap_or(0);
    holds.into_iter().filter_map(|(site, hold)| Some(crate::leaf::HoldMark {
        at: points.get(&site).map(|p| (p.x, p.y))?,
        land: crate::held_map::mark_strength(hold.land, peak_land),
        hosts: crate::held_map::mark_strength(hold.hosts, peak_hosts),
    })).collect()
}

pub fn minimap_leaf_holding(sim: &Simulation, played: Option<Id>, surfaces: &[Key])
    -> crate::leaf::MinimapLeaf {
    let allowed = played.map(|id| cosmograph::directing::readings::view(
        sim, id, cosmograph::directing::readings::Mode::Survival).sites).unwrap_or_default();
    disclosed_map(sim, played, surfaces, Some(&allowed))
}

pub fn disclosed_map(sim: &Simulation, played: Option<Id>, surfaces: &[Key], disclosed: Option<&BTreeSet<Id>>)
    -> crate::leaf::MinimapLeaf {
    map_for(sim, played, surfaces, disclosed, None)
}

pub fn lineage_map(sim: &Simulation, played: Option<Id>, surfaces: &[Key], lineage: &str)
    -> crate::leaf::MinimapLeaf {
    let homes = cosmograph::directing::readings::starts::homes(sim, lineage);
    map_for(sim, played, surfaces, Some(&homes.into_keys().collect()), Some(lineage))
}

fn map_for(sim: &Simulation, played: Option<Id>, surfaces: &[Key], disclosed: Option<&BTreeSet<Id>>,
    lineage: Option<&str>) -> crate::leaf::MinimapLeaf {
    let scene = minimap_scene(sim);
    let holders = match lineage {
        None => dominant_lineages(sim),
        Some(name) => disclosed.into_iter().flatten().map(|&site| (site, Some(name.to_owned()))).collect(),
    };
    let points = site_points(sim);
    let tints = scene
        .regions
        .iter()
        .map(|region| {
            let item = &scene.items[region.members[0].0 as usize];
            let source = &scene.sources[item.source.0 as usize];
            let id: Id = source.id.trim_start_matches("site:").parse().expect("minimap sources are sites");
            holders.get(&id).cloned().flatten().map(|l| lineage_tint(&l))
        })
        .collect();
    let pop = &sim.state().population;
    let player = played
        .and_then(|c| pop.get(c))
        .and_then(|e| e.resident_site()).and_then(|site| points.get(&site))
        .map(|p| (p.x, p.y));
    let mut leaf = crate::leaf::MinimapLeaf::new(scene, tints, player).with_holds(hold_marks(sim, surfaces));
    leaf.population = bands::PopulationMap::read(sim, &points, disclosed, lineage);
    leaf
}
