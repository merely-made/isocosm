use super::*;
use cosmograph::population::dynamics::{Doing, SiteTier};
use isometer_core::figure::{Figure, Posture};
use sprigging::{PaintCx, Path, solid_stroke};
use std::collections::BTreeSet;

#[derive(Default, PartialEq)]
pub(crate) struct PopulationMap {
    sites: Vec<(Vec2, SiteTier)>,
    bands: Vec<Group>,
    spacing: f32,
}

#[derive(PartialEq)]
struct Group {
    at: Vec2,
    figure: Figure,
    count: u64,
    tint: ColorF,
}

impl PopulationMap {
    pub(super) fn read(sim: &Simulation, points: &BTreeMap<Id, Vec2>, disclosed: Option<&BTreeSet<Id>>, lineage: Option<&str>) -> Self {
        if sim.genesis().rules.daily.is_none() { return Self::default(); }
        let tiers = sim.site_tiers();
        let sites = tiers.iter().filter_map(|(site, tier)| Some((*points.get(site)?, *tier))).collect();
        let visible = tiers.iter().filter_map(|(&site, tier)| match disclosed {
            Some(allowed) => (allowed.contains(&site) && matches!(tier, SiteTier::Ring(_))).then_some(site),
            None => Some(site),
        }).collect();
        let spacing = sim.genesis().grid().map_or_else(
            || EXTENT * 0.7 * std::f32::consts::TAU / points.len().max(1) as f32,
            |g| EXTENT * 2.0 / g.width.max(g.height).max(1) as f32,
        );
        let mut map = Self { sites, bands: Vec::new(), spacing };
        let Ok(reading) = sim.bands_in(&visible) else { return map };
        for (site, bands) in reading {
            let Some(centre) = points.get(&site) else { continue };
            for band in bands {
                if lineage.is_some_and(|line| line != band.lineage) { continue; }
                let Some(doc) = sim.state().population.get(band.first).and_then(|e| e.body.as_ref()) else { continue };
                let posture = match band.doing {
                    Doing::Growing => Posture::Upright,
                    Doing::Feeding => Posture::Bent,
                    Doing::Searching => Posture::Reaching,
                    Doing::Resting => Posture::Low,
                    Doing::Dormant => Posture::Curled,
                    Doing::Dead => Posture::Fallen,
                };
                let [dx, dy] = band.at.map(|v| (f32::from(v) / 65536.0 - 0.5) * spacing);
                let tint = if band.doing == Doing::Dead { ColorF::new(0.55, 0.50, 0.46, 0.8) } else { lineage_tint(&band.lineage) };
                map.bands.push(Group { at: Vec2::new(centre.x + dx, centre.y + dy),
                    figure: Figure::of(doc, posture), count: band.count, tint });
            }
        }
        map
    }

    pub(crate) fn paint(&self, cx: &mut PaintCx<'_>, screen: impl Fn(Vec2) -> Vec2) {
        let span = (screen(Vec2::new(self.spacing, 0.0)).x - screen(Vec2::new(0.0, 0.0)).x).abs();
        let unit = (span * 0.105).clamp(1.1, 7.5);
        for group in &self.bands {
            let at = screen(group.at);
            for [dx, dy] in Figure::group(group.count) {
                for outline in &group.figure.outlines {
                    let [[x,y], rest @ ..] = outline.map(|[u,v]| [at.x + unit * (dx + u), at.y + unit * (dy + v)]);
                    let mut path = Path::new().move_to(x,y);
                    for [x,y] in rest { path = path.line_to(x,y); }
                    cx.fill_path(path.close().build(), group.tint);
                }
            }
        }
        let r = (span * 0.1).clamp(1.8, 4.5);
        for (centre, tier) in &self.sites {
            let p = screen(*centre);
            let (x,y) = (p.x - 0.32 * span, p.y - 0.32 * span);
            let edge = Some(solid_stroke(ColorF::new(0.12, 0.15, 0.19, 0.92), 0.8));
            let (path, color) = match tier {
                SiteTier::Minute => (Path::new().move_to(x, y-r).line_to(x+r, y+r).line_to(x-r, y+r).close().build(),
                    ColorF::new(1.0,0.83,0.35,1.0)),
                SiteTier::Ring(_) => (Path::new().move_to(x-r, y-r).line_to(x+r, y-r).line_to(x+r, y+r)
                    .line_to(x-r, y+r).close().build(), ColorF::new(0.42,0.93,0.77,1.0)),
                SiteTier::Day => (Path::circle(x,y,r*0.75), ColorF::new(0.77,0.82,0.92,1.0)),
            };
            cx.path(path, Some(color), edge);
        }
    }
}

#[test]
fn band_marks_are_bounded_by_the_lifes_map_and_do_not_change_the_world() {
    let mut f = cosmograph::Founding::starter(1403);
    f.daily = Some(Default::default());
    f.real_time = true;
    let mut sim = Simulation::new(f.generate().unwrap(), cosmograph::Execution::Grouped).unwrap();
    sim.advance(1).unwrap();
    let id = *sim.state().population.groups.iter().find(|(_,g)| g.entity.body.is_some()).unwrap().0;
    sim.inspect(id).unwrap();
    sim.advance(1).unwrap();
    let points = site_points(&sim);
    let before = sim.state_hash();
    let hidden = PopulationMap::read(&sim, &points, Some(&BTreeSet::new()), None);
    assert_eq!(hidden.sites.len(), points.len());
    assert!(hidden.bands.is_empty());
    let (site, bands) = sim.site_tiers().into_iter().filter(|(_,tier)| matches!(tier, SiteTier::Ring(_)))
        .find_map(|(site,_)| {
            let bands = sim.bands(site).unwrap();
            (!bands.is_empty()).then_some((site, bands))
        }).unwrap();
    let near = PopulationMap::read(&sim, &points, Some(&BTreeSet::from([site])), None);
    let all = PopulationMap::read(&sim, &points, None, None);
    assert!(PopulationMap::read(&sim, &points, Some(&BTreeSet::from([site])), Some("absent")).bands.is_empty());
    assert_eq!(near.bands.len(), bands.len());
    assert!(all.bands.len() > near.bands.len());
    assert_eq!(near.bands.iter().map(|g| g.count).sum::<u64>(), bands.iter().map(|g|g.count).sum::<u64>());
    assert_eq!(before, sim.state_hash());
}
