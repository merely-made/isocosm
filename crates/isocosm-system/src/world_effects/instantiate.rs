//! Templates into world effects.

use super::areas::{cells, corner, shapes};
use super::{Aim, Area, At, Effect, Instancing, Matter, Mode, Template, Way};
use cosmograph::hunks::{FillMode, WorldEffect};
use isocosm_core::lattice::Spot;
use isometer_core::hunk::MOTION_SCALE;
use isometer_space::hunks::MatterTo;
use isometer_space::{Edit, Op, Shape};

/// The emitter channel an ignition stands on, for one tick: a world that
/// burns declares its heat channel under this key (the hunks plan's H15).
pub const FIRE: &str = "fire";

/// An ignition's heat for its one tick, the sim's (the table ignites with it
/// too).
pub const IGNITES: i64 = cosmograph::cells::IGNITES;

fn area(t: &Template) -> Option<&Area> {
    match t {
        Template::Strike { area, .. }
        | Template::Ignite { area }
        | Template::Carve { area, .. }
        | Template::Fill { area, .. }
        | Template::Open { area, .. }
        | Template::Shift { area }
        | Template::Emit { area, .. }
        | Template::Drain { area, .. }
        | Template::Push { area, .. } => Some(area),
        Template::Pour { .. } => None,
    }
}

/// The world effects of one effect of a record, each with the spot its
/// line of effect runs from: the caster for an area that leaves the caster
/// (a cone, a line, anything standing on them), else the area's own point.
pub(super) fn effect(
    e: &Effect,
    damage: u64,
    aim: &Aim,
    ctx: &Instancing,
) -> Result<Vec<(WorldEffect, Spot)>, String> {
    let walls = matches!(
        area(&e.template),
        Some(Area::Wall { .. } | Area::Panels { .. })
    );
    let anchors: Vec<Spot> = match e.at {
        At::Caster => vec![aim.from],
        // A wall stands once and takes the further points as its path.
        At::Point if walls => vec![aim.to],
        At::Point => std::iter::once(aim.to)
            .chain(aim.points.iter().copied())
            .take(usize::try_from(e.count.max(1)).unwrap_or(usize::MAX))
            .collect(),
    };
    let cast = e.at == At::Caster
        || matches!(
            area(&e.template),
            Some(Area::Cone { .. } | Area::Line { .. })
        );
    let mut out = Vec::new();
    for anchor in anchors {
        let from = if cast { aim.from } else { anchor };
        out.extend(
            one(&e.template, e.at, damage, aim, anchor, ctx)?
                .into_iter()
                .map(|w| (w, from)),
        );
    }
    Ok(out)
}

fn expiry(ctx: &Instancing, lasts_s: Option<u64>) -> Result<Option<u64>, String> {
    lasts_s.map(|s| ctx.clock.seconds(s)).transpose()
}

fn material(ctx: &Instancing, name: &str) -> Result<(String, u8), String> {
    ctx.materials
        .get(name)
        .cloned()
        .ok_or_else(|| format!("the world names no material for {name}"))
}

/// Ledger units in `gallons`: 231 cubic inches each, over a cell of
/// `60 / cells_per_square` inches a side, at least one unit.
fn units(ctx: &Instancing, gallons: u64) -> u64 {
    let cps = u128::from(ctx.lattice.cells_per_square.max(1));
    let feet = u128::from(ctx.edition.feet_per_square().max(1));
    let side_in = 12 * feet;
    let cells_x = u128::from(gallons) * 231 * cps * cps * cps / (side_in * side_in * side_in);
    u64::try_from(cells_x.saturating_mul(u128::from(ctx.units_per_cell)))
        .unwrap_or(u64::MAX)
        .max(1)
}

fn edit(
    op: Op,
    shape: Shape,
    matter: MatterTo,
    mode: FillMode,
    expires: Option<u64>,
) -> WorldEffect {
    WorldEffect::Edit {
        edit: Edit { op, shape },
        matter,
        mode,
        limit: None,
        expires,
    }
}

fn one(
    t: &Template,
    at: At,
    damage: u64,
    aim: &Aim,
    anchor: Spot,
    ctx: &Instancing,
) -> Result<Vec<WorldEffect>, String> {
    let shapes_of = |a: &Area| shapes(ctx, a, at, aim, anchor);
    Ok(match t {
        Template::Strike { area, kind, fixed } => shapes_of(area)?
            .into_iter()
            .map(|shape| WorldEffect::Strike {
                shape,
                damage: fixed.unwrap_or(damage),
                kind: kind.clone(),
            })
            .collect(),
        Template::Ignite { area } => shapes_of(area)?
            .into_iter()
            .map(|shape| WorldEffect::Emit {
                channel: FIRE.into(),
                shape,
                rate: IGNITES,
                expires: Some(ctx.clock.tick + 1),
            })
            .collect(),
        Template::Carve { area, matter } => {
            let to = match matter {
                Matter::Carver => MatterTo::Carver,
                Matter::Heap => MatterTo::Heap,
            };
            shapes_of(area)?
                .into_iter()
                .map(|s| edit(Op::Carve, s, to, FillMode::AirOnly, None))
                .collect()
        },
        Template::Fill {
            area,
            material: m,
            mode,
            lasts_s,
        } => {
            let (_, id) = material(ctx, m)?;
            let mode = match mode {
                Mode::AirOnly => FillMode::AirOnly,
                Mode::DisplaceLoose => FillMode::DisplaceLoose,
                Mode::ReplaceSoft => FillMode::ReplaceSoft,
            };
            let expires = expiry(ctx, *lasts_s)?;
            shapes_of(area)?
                .into_iter()
                .map(|s| edit(Op::Fill(id), s, MatterTo::Carver, mode, expires))
                .collect()
        },
        Template::Open { area, lasts_s } => {
            let expires = expiry(ctx, Some(*lasts_s))?;
            shapes_of(area)?
                .into_iter()
                .map(|s| edit(Op::Carve, s, MatterTo::Source, FillMode::AirOnly, expires))
                .collect()
        },
        Template::Shift { area } => {
            let to = aim
                .drawn
                .clone()
                .ok_or("moving matter needs the shape it becomes")?;
            shapes_of(area)?
                .into_iter()
                .map(|from| WorldEffect::Shift {
                    from,
                    to: to.clone(),
                })
                .collect()
        },
        Template::Emit {
            area,
            channel,
            rate,
            lasts_s,
        } => {
            let expires = expiry(ctx, *lasts_s)?;
            shapes_of(area)?
                .into_iter()
                .map(|shape| WorldEffect::Emit {
                    channel: channel.clone(),
                    shape,
                    rate: *rate,
                    expires,
                })
                .collect()
        },
        Template::Pour { .. } | Template::Drain { .. } => fluid(t, at, aim, anchor, ctx)?,
        Template::Push { area, feet, way } => {
            let impulse = impulse(ctx, aim, anchor, *feet, *way);
            shapes_of(area)?
                .into_iter()
                .map(|shape| WorldEffect::Push { shape, impulse })
                .collect()
        },
    })
}

/// A push's change of velocity, `feet` a second away from the caster,
/// toward it, or up, in 1/`MOTION_SCALE` cells a second.
fn impulse(ctx: &Instancing, aim: &Aim, anchor: Spot, feet: u32, way: Way) -> [i64; 3] {
    let speed = cells(ctx, feet) * MOTION_SCALE;
    let step = [
        (i64::from(anchor.square.col) - i64::from(aim.from.square.col)).signum(),
        (i64::from(anchor.square.row) - i64::from(aim.from.square.row)).signum(),
    ];
    let step = if step == [0, 0] { [1, 0] } else { step };
    match way {
        Way::Up => [0, speed, 0],
        Way::Away => [step[0] * speed, 0, step[1] * speed],
        Way::Toward => [-step[0] * speed, 0, -step[1] * speed],
    }
}

/// A pour at the anchor's corner, or a drain over the area.
fn fluid(
    t: &Template,
    at: At,
    aim: &Aim,
    anchor: Spot,
    ctx: &Instancing,
) -> Result<Vec<WorldEffect>, String> {
    Ok(match t {
        Template::Pour {
            material: m,
            gallons,
        } => vec![WorldEffect::Pour {
            material: material(ctx, m)?.0,
            at: corner(ctx, anchor),
            units: units(ctx, *gallons),
        }],
        Template::Drain {
            area,
            material: m,
            gallons,
        } => {
            let key = material(ctx, m)?.0;
            shapes(ctx, area, at, aim, anchor)?
                .into_iter()
                .map(|shape| WorldEffect::Drain {
                    material: key.clone(),
                    shape,
                    units: units(ctx, *gallons),
                })
                .collect()
        },
        _ => Vec::new(),
    })
}
