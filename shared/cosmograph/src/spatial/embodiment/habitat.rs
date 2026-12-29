use super::*;
use crate::simulation::Genesis;

pub const VERSION: u32 = 5;
pub const ENTERING: u32 = 6;
pub const BANDS: u32 = 7;
pub const RETRY_STANDS: u32 = 8;
pub const MAX_STANDS: usize = 256;
const STRIDE: i64 = 128;
const MARGIN: i64 = 64;

pub fn whole_site(sim: &Simulation) -> bool {
    sim.genesis().rules.spatial_templates.as_ref().is_some_and(|t| t.version >= VERSION)
}

pub fn site_window(t: &Templates, at: [i64; 3]) -> Window {
    if t.version < VERSION { return t.window.clone(); }
    let width = STRIDE + 2 * MARGIN;
    let min = [0, 1].map(|k| {
        let lo = at[2 * k].div_euclid(STRIDE) * STRIDE - MARGIN;
        lo.clamp(t.window.min[k], (t.window.max[k] - width).max(t.window.min[k]))
    });
    Window { min, max: [0, 1].map(|k| (min[k] + width).min(t.window.max[k])), depth:t.window.depth }
}

pub fn declare_site(g: &mut Genesis) -> Result<()> {
    if g.rules.spatial_templates.as_ref().is_some_and(|t| t.version >= 2) { return Ok(()); }
    founding::declare_in(g, true, None)
}

pub fn declare_site_at(g: &mut Genesis, site: Id) -> Result<()> {
    if !g.sites.contains_key(&site) { return Err("examined site absent".into()); }
    if g.rules.spatial_templates.as_ref().is_some_and(|t| t.version >= 2) {
        return Err("physical founding already declared".into());
    }
    founding::declare_in(g, true, Some(site))
}

pub fn place_in_site(sim: &Simulation, t: &Templates, id: Id, site: Id,
    placed: &BTreeMap<Id, Pose>, preferred: Option<[u16; 2]>) -> Result<Pose> {
    if let Some(at) = preferred {
        let centre = [0, 1].map(|k| {
            let span = i128::from(t.window.max[k]) - i128::from(t.window.min[k]);
            t.window.min[k] + (span * i128::from(at[k]) / 65536) as i64
        });
        if let Ok(pose) = stand_within(sim, t, id, site, &t.window, placed, &BTreeMap::new(), Some(centre)) {
            return Ok(pose);
        }
        return draw_within(sim, t, id, site, &t.window, placed, &mut BTreeSet::new());
    }
    place_within(sim, t, id, site, &t.window, placed)
}

pub fn place_within(sim: &Simulation, t: &Templates, id: Id, site: Id, within: &Window,
    placed: &BTreeMap<Id, Pose>) -> Result<Pose> {
    stand_within(sim, t, id, site, within, placed, &sim.placement_food_among(id, site, placed.keys().copied()), None)
}

pub fn place_entering(sim: &Simulation, t: &Templates, id: Id, site: Id, border: Border,
    placed: &BTreeMap<Id, Pose>) -> Result<Option<Pose>> {
    let doc = sim.state().population.get(id).and_then(|e| e.body.as_ref()).ok_or("habitat body absent")?;
    let thick = 2 * (i64::from(doc.aabb().extent().into_iter().max().unwrap_or(0)) + SEARCH_REACH) + 1;
    let (w, mut strip) = (&t.window, t.window.clone());
    match border.enters % 4 {
        0 => strip.max[1] = (w.min[1] + thick).min(w.max[1]),
        1 => strip.min[0] = (w.max[0] - thick).max(w.min[0]),
        2 => strip.min[1] = (w.max[1] - thick).max(w.min[1]),
        _ => strip.max[0] = (w.min[0] + thick).min(w.max[0]),
    }
    let frames = sim.state().attention.frames();
    if !frames.is_empty() {
        let cut = frames.iter().find_map(|f| match f {
            crate::attention::Region::Frame { site: s, min, max } if *s == site => {
                let lo = [0, 1].map(|k| strip.min[k].max(min[k]));
                let hi = [0, 1].map(|k| strip.max[k].min(max[k]));
                (0..2).all(|k| lo[k] < hi[k]).then(|| Window { min: lo, max: hi, depth: strip.depth })
            }
            _ => None,
        });
        let Some(cut) = cut else { return Ok(None) };
        strip = cut;
    }
    draw_within(sim, t, id, site, &strip, placed, &mut BTreeSet::new()).map(Some)
}

pub fn draw_within(sim: &Simulation, t: &Templates, id: Id, site: Id, within: &Window,
    placed: &BTreeMap<Id, Pose>, crowded: &mut BTreeSet<Vec<Id>>) -> Result<Pose> {
    let edible = sim.placement_food_among(id, site, placed.keys().copied());
    let food: Vec<Id> = edible.keys().copied().filter(|f| placed.contains_key(f)).collect();
    if !food.is_empty() && !crowded.contains(&food) {
        if let Ok(pose) = stand_within(sim, t, id, site, within, placed, &edible, None) {
            return Ok(pose);
        }
        crowded.insert(food);
    }
    stand_within(sim, t, id, site, within, placed, &BTreeMap::new(), None)
}

pub fn arrive_near(sim: &Simulation, t: &Templates, id: Id, site: Id, food: Id, at: [i64; 3],
    reach: u64, yaw: Yaw, placed: &BTreeMap<Id, Pose>) -> Result<Pose> {
    let entity = sim.state().population.get(id).ok_or("arriving actor absent")?;
    let blocked: Vec<_> = placed.iter().filter(|(other, _)| **other != id).filter_map(|(other, p)|
        sim.state().population.get(*other)?.body.as_ref().and_then(|d| boxes(d, p).ok()))
        .flatten().collect();
    let volume = sim.site_volume(site, &site_window(t, at))?;
    let mut grounding = Grounding::new(&volume).with_articulation(true).with_walking(t.walking)
        .with_balance(balance_for(sim, entity)?);
    let meal = placed.get(&food).and_then(|p| {
        let doc = sim.state().population.get(food)?.body.as_ref()?;
        FoodStand::of(&volume, doc, p, reach).ok()
    });
    if let Some(meal) = meal
        && let Ok(pose) = grounding.find_member(entity, at, yaw, t.eye, &blocked, Some(&[meal])) {
        return Ok(pose);
    }
    grounding.with_spacing(t.body_spacing)
        .find_member(entity, at, yaw, t.eye, &blocked, None)
}

fn stand_within(sim: &Simulation, t: &Templates, id: Id, site: Id, within: &Window,
    placed: &BTreeMap<Id, Pose>, edible: &BTreeMap<Id, u64>, preferred: Option<[i64; 2]>) -> Result<Pose> {
    let entity = sim.state().population.get(id).ok_or("habitat actor absent")?;
    let doc = entity.body.as_ref().ok_or("habitat body absent")?;
    let margin = i64::from(doc.aabb().extent().into_iter().max().unwrap_or(0)) + SEARCH_REACH;
    let centre = [0,1].map(|k| {
        if let Some(at) = preferred { return at[k]; }
        let span = (within.max[k]-within.min[k]-2*margin).max(1);
        within.min[k] + margin.min((within.max[k]-within.min[k])/2)
            + (crate::draw(sim.genesis().seed,"habitat-anchor",&[site,id,k as u64]) % span as u64) as i64
    });
    let centre = [centre[0],0,centre[1]];
    let yaw = (0..crate::draw(sim.genesis().seed,"body-stand-yaw",&[site,id])%4)
        .fold(Yaw::Zero, |y,_| y.compose(Yaw::Quarter));
    let mut anchors = vec![centre];
    let inside = |at: &[i64; 3]| (0..2).all(|k| (within.min[k]..within.max[k]).contains(&at[2 * k]));
    if !edible.is_empty() {
        anchors = placed.iter().filter(|(id,p)| edible.contains_key(id) && inside(&p.at)).map(|(_,p)| p.at).collect();
        anchors.sort_by_key(|a| a[0].abs_diff(centre[0])+a[2].abs_diff(centre[2]));
        anchors.truncate(4);
        if anchors.is_empty() { anchors.push(centre); }
    }
    let blocked: Vec<_> = placed.iter().filter_map(|(id,p)|
        sim.state().population.get(*id)?.body.as_ref().and_then(|d| boxes(d,p).ok()))
        .flatten().collect();
    let mut searched_food_windows = Vec::new();
    for anchor in anchors {
        let w = site_window(t,anchor);
        if searched_food_windows.contains(&w) { continue; }
        let volume = sim.site_volume(site,&w)?;
        let mut grounding = Grounding::new(&volume).with_articulation(true).with_walking(t.walking).with_spacing(t.body_spacing)
            .with_balance(balance_for(sim,entity)?);
        let foods: Vec<_> = placed.iter().filter_map(|(id,p)| {
            let search = *edible.get(id)?;
            FoodStand::of(&volume,sim.state().population.get(*id)?.body.as_ref()?,p,search).ok()
        }).collect();
        let answer = if foods.is_empty() {
            grounding.find_member(entity,anchor,yaw,t.eye,&blocked,None)
        } else {
            searched_food_windows.push(w);
            grounding.find_member(entity,centre,yaw,t.eye,&blocked,Some(&foods))
        };
        if let Ok(pose) = answer && inside(&pose.at) { return Ok(pose); }
    }
    Err("no supported unoccupied habitat stand within placement budget".into())
}

pub fn settle(sim: &Simulation, t: &Templates, id: Id, site: Id, pose: &Pose,
    placed: &BTreeMap<Id, Pose>) -> Result<Pose> {
    let entity = sim.state().population.get(id).ok_or("settling actor absent")?;
    let blocked: Vec<_> = placed.iter().filter(|(other, _)| **other != id).filter_map(|(other, p)|
        sim.state().population.get(*other)?.body.as_ref().and_then(|d| boxes(d, p).ok()))
        .flatten().collect();
    let volume = sim.site_volume(site, &site_window(t, pose.at))?;
    Grounding::new(&volume).with_articulation(true).with_walking(t.walking).with_spacing(t.body_spacing)
        .with_balance(balance_for(sim, entity)?)
        .find_member(entity, pose.at, pose.yaw, t.eye, &blocked, None)
}

pub(super) fn stands(g: &Genesis, t: &Templates, initial_site: Option<Id>) -> Result<BTreeMap<Id, Vec<Stand>>> {
    let mut source = g.clone();
    let mut declaration = t.clone();
    declaration.crossings.clear();
    declaration.stands.clear();
    source.rules.spatial_templates = Some(declaration);
    let guide = Simulation::new(source, crate::Execution::Grouped)?;
    let mut out = BTreeMap::new();
    for &site in g.sites.keys() {
        if initial_site.is_some_and(|focus| focus != site) { out.insert(site, Vec::new()); continue; }
        let mut placed = BTreeMap::new();
        for id in candidates(&g.population, site) {
            let _span = crate::profile::Span::new("habitat.founder");
            if let Ok(pose) = place_in_site(&guide,t,id,site,&placed,None) { placed.insert(id,pose); }
        }
        out.insert(site,placed.into_iter().map(|(id,p)|
            Stand { at:p.at,yaw:p.yaw,actor:Some(id),feet:p.feet }).collect());
    }
    Ok(out)
}

fn candidates(population: &crate::population::Population, site: Id) -> impl Iterator<Item = Id> + '_ {
    [true, false].into_iter().flat_map(move |producer| {
        population.groups.iter().filter_map(move |(&first, group)| {
            let body = &group.entity;
            (body.alive && body.body.is_some() && body.resident_site() == Some(site)
                && !crate::directing::is_participant(body)
                && body.traits.contains("life:producer") == producer)
                .then_some(first..first + group.count)
        }).flatten()
    }).take(MAX_STANDS)
}

#[test]
fn founding_stands_take_the_first_producers_without_enumerating_residents() {
    use isometer_core::{BodyDocument, VolumeRef};
    let source = crate::Founding::default().generate().unwrap().population;
    let mut entity = source.get(source.next_id - 1).unwrap().clone();
    entity.place = 0;
    entity.body = Some(BodyDocument::new(VolumeRef::from_tag(1), [1; 3]));
    entity.traits.remove("life:producer");
    let mut population = crate::population::Population::default();
    population.insert(entity.clone(), 1_000_000_000_000).unwrap();
    entity.traits.insert("life:producer".into());
    let first = population.insert(entity, 1_000_000_000_000).unwrap();
    let expected: Vec<_> = (first..first + MAX_STANDS as u64).collect();
    assert_eq!(candidates(&population, 0).collect::<Vec<_>>(), expected);
    population.lift(first + 77).unwrap();
    assert_eq!(candidates(&population, 0).collect::<Vec<_>>(), expected);
    assert_eq!(candidates(&population, 1).count(), 0);
}
