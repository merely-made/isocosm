use super::{Action, PackSet, State, clock, frame};
use cosmograph::{
    Command, Session,
    hunks::{Section, SectionGrid, WorldEffect},
    schema::{EditBy, Id},
};
use cosmograph_overlay::OrdinaryAccess;
use isocosm_core::RollRecord;
use isocosm_core::lattice::{Lattice, Spot};
use isocosm_system::lattice::Edition;
use isocosm_system::world_effects::{Aim, Emission, Instancing, Scale, WorldRecords, read_strike};
use isometer_space::{Atlas, Edit, Op, Shape};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UseAim {
    pub to: [i64; 3],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<[i64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawn: Option<Shape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
}

pub(super) fn check_grid(grid: SectionGrid, side: u64) -> Result<(), String> {
    if u64::from(grid.cells_per_square) >= side {
        return Err("object section spans a whole site side; calibrate the table".into());
    }
    Ok(())
}

fn check_aim(session: &Session, aim: &UseAim) -> Result<(), String> {
    let atlas = session.sim.atlas()?;
    let side = atlas.footprint().side;
    let cell = |p: &[i64; 3]| p.iter().all(|&v| i32::try_from(v).is_ok());
    for p in std::iter::once(&aim.to).chain(&aim.points) {
        if !cell(p) || [p[0], p[2]].iter().any(|&v| v < 0 || v as u64 >= side) {
            return Err("aim outside the caster's site or native section range".into());
        }
    }
    let Some(shape) = &aim.drawn else {
        return Ok(());
    };
    let size = |n: &u64| u32::try_from(*n).is_ok();
    let bounded = match shape {
        Shape::Box { min, max } => cell(min) && cell(max),
        Shape::Sphere { centre, radius } => cell(centre) && size(radius),
        Shape::Route { points, radius } => points.iter().all(cell) && size(radius),
        Shape::Wall {
            points,
            thickness,
            height,
        } => points.iter().all(cell) && size(thickness) && size(height),
        Shape::OrientedBox { centre, half, .. } => cell(centre) && half.iter().all(size),
        Shape::Content { .. } => false,
    };
    if !bounded {
        return Err("invalid drawn shape or native section range".into());
    }
    Edit {
        op: Op::Carve,
        shape: shape.clone(),
    }
    .check(&atlas)?;
    let [lo, hi] = shape.extent(&atlas)?;
    if [0, 2]
        .iter()
        .any(|&k| hi[k] <= 0 || (lo[k] >= 0 && lo[k] as u64 >= side))
    {
        return Err("drawn shape outside the caster's site".into());
    }
    Ok(())
}

const FOOT: u64 = 304_800;

pub(crate) fn records(set: &PackSet) -> Result<(WorldRecords, Edition), String> {
    let edition = Edition::from_pack(&set.edition)
        .ok_or_else(|| format!("{} measures no board for world effects", set.edition))?;
    let primary = *set.resolve()?.first().ok_or("an edition with no pack")?;
    Ok((WorldRecords::from_pack(primary)?, edition))
}

pub(crate) fn lattice(state: &State, session: &Session, site: Id, edition: Edition) -> Lattice {
    if let Some(fixed) = session.sim.state().sections.get(&site) {
        return Lattice {
            origin: fixed.grid.origin,
            cells_per_square: fixed.grid.cells_per_square,
        };
    }
    let unit = session.sim.genesis().world.base_unit_micrometres.max(1);
    let physical = (u64::from(edition.feet_per_square()) * FOOT + unit / 2) / unit;
    Lattice {
        origin: [0, 0, 0],
        cells_per_square: state
            .cells_per_square
            .unwrap_or_else(|| u32::try_from(physical).unwrap_or(u32::MAX))
            .max(1),
    }
}

fn spot(lattice: &Lattice, at: [i64; 3]) -> Result<Spot, String> {
    Ok(Spot {
        square: lattice
            .square_of(at)
            .ok_or("a use aimed past the board's squares")?,
        floor: at[1],
    })
}

fn middle(lattice: &Lattice, spot: Spot) -> [i64; 3] {
    let [[x0, x1], [z0, z1]] = lattice.columns(spot.square);
    let half = i64::from(lattice.cells_per_square.max(1)) / 2;
    [(x0 + x1 - 1) / 2, spot.floor + half, (z0 + z1 - 1) / 2]
}

pub(super) fn standing(session: &Session, site: Id, at: [i64; 3]) -> Result<[i64; 3], String> {
    let atlas = session.sim.atlas()?;
    let side = i64::try_from(Atlas::footprint(&atlas).side).unwrap_or(i64::MAX);
    let column = Shape::Box {
        min: [at[0], at[1].saturating_sub(side - 2), at[2]],
        max: [at[0] + 1, at[1] + 1, at[2] + 1],
    };
    let cells = SectionGrid {
        origin: [0, 0, 0],
        cells_per_square: 1,
    };
    let under = session
        .sim
        .sections_in(site, cells, &column)?
        .iter()
        .flat_map(|s| s.cells.iter().map(|(c, _)| *c))
        .filter(|c| c[0] == at[0] && c[2] == at[2] && c[1] <= at[1])
        .map(|c| c[1])
        .max();
    Ok([at[0], under.map_or(at[1], |y| y + 1), at[2]])
}

fn material(
    state: &State,
    session: &Session,
    records: &WorldRecords,
    name: &str,
) -> Option<(String, u8)> {
    let materials = &session.sim.genesis().world.materials;
    let tail = |key: &str| key.rsplit(':').next().unwrap_or(key).to_owned();
    let rows = &records.sections.materials;
    let found = match state.materials.get(name) {
        Some(key) => materials.iter().position(|m| m.key == *key),
        None => materials
            .iter()
            .position(|m| m.key == name || tail(&m.key) == name)
            .or_else(|| {
                materials.iter().position(|m| {
                    rows.get(&m.key)
                        .or_else(|| rows.get(&tail(&m.key)))
                        .map(String::as_str)
                        == Some(name)
                })
            }),
    }?;
    Some((materials[found].key.clone(), u8::try_from(found).ok()?))
}

pub(super) fn walk(from: [i64; 3], to: [i64; 3]) -> impl Iterator<Item = [i64; 3]> {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let n = d.iter().map(|c| c.abs()).max().unwrap_or(0);
    (1..n).map(move |i| {
        let at = |k: usize| from[k] + (2 * d[k] * i + n * d[k].signum()) / (2 * n);
        [at(0), at(1), at(2)]
    })
}

fn seen(origin: [i64; 3], sections: &[Section]) -> Vec<bool> {
    let mut solid: HashMap<[i64; 3], usize> = HashMap::new();
    for (i, s) in sections.iter().enumerate() {
        solid.extend(s.cells.iter().map(|(c, _)| (*c, i)));
    }
    let far = |c: &[i64; 3]| (0..3).map(|k| (c[k] - origin[k]).pow(2)).sum::<i64>();
    sections
        .iter()
        .enumerate()
        .map(|(i, s)| {
            s.cells
                .iter()
                .map(|(c, _)| *c)
                .min_by_key(|c| (far(c), *c))
                .is_some_and(|near| {
                    walk(origin, near).all(|c| solid.get(&c).is_none_or(|j| *j == i))
                })
        })
        .collect()
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Admitted {
    pub effects: usize,
    pub struck: usize,
    pub emptied: usize,
}

impl Admitted {
    pub(super) fn note(&self) -> String {
        if self.effects == 0 && self.struck == 0 {
            return "no matter in reach".into();
        }
        format!(
            "{} world effects admitted, {} sections struck, {} emptied",
            self.effects, self.struck, self.emptied
        )
    }
}

pub(super) fn aimed(lattice: &Lattice, from: [i64; 3], aim: &UseAim) -> Result<Aim, String> {
    Ok(Aim {
        from: spot(lattice, from)?,
        to: spot(lattice, aim.to)?,
        points: aim
            .points
            .iter()
            .map(|p| spot(lattice, *p))
            .collect::<Result<_, _>>()?,
        drawn: aim.drawn.clone(),
        option: aim.option.clone(),
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn admit(
    session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>,
    state: &State,
    set: &PackSet,
    actor: u64,
    emissions: &[Emission],
    aim: &UseAim,
    by: EditBy,
) -> Result<Admitted, String> {
    let mut out = Admitted::default();
    if emissions.is_empty() {
        return Ok(out);
    }
    let (records, edition) = records(set)?;
    let body = session
        .sim
        .state()
        .population
        .get(actor)
        .filter(|b| b.alive)
        .ok_or("a use needs a living native body")?;
    let site = body
        .resident_site()
        .ok_or("a use needs a body standing in a site")?;
    let lattice = lattice(state, session, site, edition);
    check_aim(session, aim)?;
    let from = standing(session, site, frame::point(session, sections, actor)?)?;
    let aimed = aimed(&lattice, from, aim)?;
    let grid = SectionGrid {
        origin: lattice.origin,
        cells_per_square: lattice.cells_per_square,
    };
    let scale = Scale {
        cells_per_square: lattice.cells_per_square,
        feet_per_square: edition.feet_per_square(),
    };
    for emission in emissions {
        let named: BTreeMap<String, (String, u8)> = records
            .materials(&emission.record)
            .into_iter()
            .filter_map(|n| material(state, session, &records, &n).map(|m| (n, m)))
            .collect();
        let world = &session.sim.genesis().world;
        let units_per_cell = named
            .values()
            .find_map(|(_, id)| {
                let m = &world.materials[usize::from(*id)];
                m.flow.and(m.density)
            })
            .unwrap_or(1);
        let ctx = Instancing {
            edition,
            lattice,
            clock: clock(session),
            materials: &named,
            units_per_cell,
        };
        for (effect, from) in records.emit_from(emission, &aimed, &ctx)? {
            land(
                session,
                &records,
                site,
                grid,
                scale,
                effect,
                middle(&lattice, from),
                by,
                &mut out,
            )?;
        }
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn land(
    session: &mut Session,
    records: &WorldRecords,
    site: Id,
    grid: SectionGrid,
    scale: Scale,
    effect: WorldEffect,
    origin: [i64; 3],
    by: EditBy,
    out: &mut Admitted,
) -> Result<(), String> {
    let WorldEffect::Strike {
        shape,
        damage,
        kind,
    } = &effect
    else {
        if let WorldEffect::Shift { from, to } = &effect {
            let atlas = session.sim.atlas()?;
            for shape in [from, to] {
                Edit {
                    op: Op::Carve,
                    shape: shape.clone(),
                }
                .check(&atlas)?;
            }
        }
        session.command(Command::Effect { site, effect, by })?;
        out.effects += 1;
        return Ok(());
    };
    let probe = Edit {
        op: Op::Carve,
        shape: shape.clone(),
    };
    let atlas = session.sim.atlas()?;
    check_grid(grid, atlas.footprint().side)?;
    probe.check(&atlas)?;
    let struck = session.sim.sections_in(site, grid, shape)?;
    let sees = seen(origin, &struck);
    let key = |m: u8| {
        let materials = &session.sim.genesis().world.materials;
        materials
            .get(usize::from(m))
            .map_or_else(String::new, |m| m.key.clone())
    };
    let at = |s: &Section| struck.iter().position(|t| t.key == s.key);
    let hits = read_strike(&records.sections, &struck, *damage, kind, scale, key, |s| {
        at(s).is_some_and(|i| sees[i])
    });
    if hits.is_empty() {
        return Ok(());
    }
    let outcome = session.command(Command::Strike {
        site,
        grid,
        hits: hits.clone(),
        by,
    })?;
    let emptied: Vec<serde_json::Value> =
        serde_json::from_str(&outcome).map_err(|e| e.to_string())?;
    out.struck += hits.len();
    out.emptied += emptied.len();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emitted(
    session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>,
    state: &State,
    actor: u64,
    target: u64,
    emissions: &[Emission],
    by: EditBy,
) -> Result<String, String> {
    if emissions.is_empty() {
        return Ok(String::new());
    }
    let stands = |id: u64| {
        session
            .sim
            .state()
            .population
            .get(id)
            .and_then(|b| b.resident_site())
    };
    let site = stands(target)
        .filter(|s| stands(actor) == Some(*s))
        .ok_or("a use aimed at a body in another site")?;
    let to = standing(session, site, frame::point(session, sections, target)?)?;
    let aim = UseAim {
        to,
        ..UseAim::default()
    };
    let set = super::pack_set(sections)?;
    Ok(format!(
        "; {}",
        admit(session, sections, state, &set, actor, emissions, &aim, by)?.note()
    ))
}

pub(super) fn use_id(session: &Session, state: &State) -> Id {
    cosmograph::draw(
        session.sim.genesis().seed,
        "vtt:use",
        &[session.sim.state().tick, state.log.len() as u64],
    )
}

pub(super) fn rule(
    set: &PackSet,
    state: &mut State,
    session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    action: &Action,
) -> Result<Option<(String, Vec<RollRecord>)>, String> {
    match action {
        Action::RuleUse {
            actor,
            record,
            aim,
            damage,
        } => {
            frame::dm(access)?;
            let (records, _) = records(set)?;
            if !records.classified(record) {
                return Err(format!("{record} is not a record of this edition's pack"));
            }
            let mut rolls = Vec::new();
            let mut rolled = 0;
            if records.rolls(record, aim.option.as_deref()) {
                let expr = damage
                    .as_deref()
                    .ok_or("this use rolls damage: name its dice")?;
                let (total, dice) = isocosm_core::roll(expr, &mut state.rng)
                    .ok_or("the damage dice do not parse")?;
                rolled = u64::try_from(total).unwrap_or(0);
                rolls.push(RollRecord {
                    by: format!("{actor} {record}"),
                    expr: expr.into(),
                    dice,
                    total,
                });
            }
            let by = EditBy::Effect {
                effect: use_id(session, state),
                caster: *actor,
            };
            let emission = Emission {
                record: record.clone(),
                damage: rolled,
            };
            let done = admit(session, sections, state, set, *actor, &[emission], aim, by)?;
            Ok(Some((
                format!("GM ruled {record} used by {actor}: {}", done.note()),
                rolls,
            )))
        },
        Action::MapMaterial { name, key } => {
            frame::dm(access)?;
            let note = match key {
                Some(key) => {
                    if !session
                        .sim
                        .genesis()
                        .world
                        .materials
                        .iter()
                        .any(|m| m.key == *key)
                    {
                        return Err(format!("the world holds no material {key}"));
                    }
                    state.materials.insert(name.clone(), key.clone());
                    format!("GM reads the pack's {name} as {key}")
                },
                None => {
                    state.materials.remove(name);
                    format!("GM reads the pack's {name} as the world's own")
                },
            };
            Ok(Some((note, Vec::new())))
        },
        _ => Ok(None),
    }
}
