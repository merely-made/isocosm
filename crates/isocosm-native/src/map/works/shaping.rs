use super::*;

fn disc(centre: [i64; 2], radius: i64) -> impl Iterator<Item = ([i64; 2], i64)> {
    (-radius..=radius).flat_map(move |x| {
        (-radius..=radius).filter_map(move |z| {
            let away = x * x + z * z;
            (away <= radius * radius + radius).then_some(([centre[0] + x, centre[1] + z], away))
        })
    })
}

struct Columns<'a> {
    volume: &'a Volume,
    objects: BTreeSet<Cell>,
}

impl Columns<'_> {
    fn solid(&self, at: Cell) -> Option<u8> {
        if at[1] >= self.volume.ceiling() || self.objects.contains(&at) {
            return None;
        }
        let m = self.volume.materials;
        self.volume.material(at).filter(|held| *held != m.air && *held != m.water)
    }

    fn top(&self, x: i64, z: i64) -> Option<(i64, u8)> {
        (self.volume.datum..self.volume.ceiling())
            .rev()
            .find_map(|y| self.solid([x, y, z]).map(|material| (y, material)))
    }

    fn wet(&self, at: Cell) -> bool {
        at[1] < self.volume.ceiling()
            && self.volume.material(at) == Some(self.volume.materials.water)
    }

    fn open(&self, at: Cell) -> bool {
        !self.objects.contains(&at)
            && (at[1] >= self.volume.ceiling()
                || self.volume.material(at) == Some(self.volume.materials.air))
    }
}

pub(in super::super) fn land(
    session: &mut Session,
    shelf: &mut Shelf,
    hands: &mut Hands,
    input: &Land,
) -> Result<(), String> {
    native::in_region(session, input.at)?;
    let feet = native::cells_per_foot(session);
    let radius = i64::from(input.radius).clamp(1, LAND_REACH) * feet;
    let step = i64::from(input.step).clamp(1, 8) * feet;
    let centre = [input.at[0], input.at[2]];
    let min = centre.map(|v| v - radius - 1);
    let max = centre.map(|v| v + radius + 2);
    let volume = window_over(session, input.site, min, max)?;
    let columns = Columns { volume: &volume, objects: object_cells(session, input.site)? };
    let floor = volume.datum + 2;
    let (mut fill, mut cut) = (BTreeMap::new(), BTreeMap::new());
    for ([x, z], away) in disc(centre, radius) {
        let Some((top, material)) = columns.top(x, z) else { continue };
        let falloff = (step * (radius * radius + radius + 1 - away) + radius * radius / 2)
            / (radius * radius + radius + 1);
        let falloff = falloff.max(1);
        let goal = match input.how {
            Sculpt::Raise => top + falloff,
            Sculpt::Lower => top - falloff,
            Sculpt::Level => input.at[1],
            Sculpt::Smooth => {
                let (mut sum, mut count) = (0, 0);
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        if let Some((near, _)) = columns.top(x + dx, z + dz) {
                            (sum, count) = (sum + near, count + 1);
                        }
                    }
                }
                (sum + count / 2).div_euclid(count.max(1))
            },
        };
        let goal = goal.max(floor);
        for y in top + 1..=goal {
            if columns.open([x, y, z]) || columns.wet([x, y, z]) {
                fill.insert([x, y, z], material);
            }
        }
        for y in goal + 1..=top {
            if columns.solid([x, y, z]).is_some() {
                cut.insert([x, y, z], 1);
            }
        }
    }
    let edits: Vec<_> = [brush(Op::Carve, &cut), brush(Op::Stamp, &fill)]
        .into_iter()
        .flatten()
        .collect();
    if edits.is_empty() {
        return Err("the ground there is already like that".into());
    }
    let (made, _) = hands.run(session, input.site, edits)?;
    shelf.together(made);
    Ok(())
}

pub(in super::super) fn water(
    session: &mut Session,
    hands: &mut Hands,
    input: &Water,
) -> Result<(), String> {
    native::in_region(session, input.at)?;
    let feet = native::cells_per_foot(session);
    let radius = i64::from(input.radius).clamp(1, LAND_REACH) * feet;
    let depth = i64::from(input.depth).clamp(1, WATER_DEPTH) * feet;
    let water = water_of(session)?;
    let centre = [input.at[0], input.at[2]];
    let volume = window_over(session, input.site, centre.map(|v| v - radius), centre.map(|v| v + radius + 1))?;
    let columns = Columns { volume: &volume, objects: object_cells(session, input.site)? };
    let surface = input.at[1] + depth - 1;
    let lowest = input.at[1] - 2 * WATER_DEPTH;
    let mut cells = BTreeMap::new();
    for ([x, z], _) in disc(centre, radius) {
        if !volume.holds(x, z) {
            continue;
        }
        if input.remove {
            let wet = (lowest..=surface.max(input.at[1] + WATER_DEPTH))
                .map(|y| [x, y, z])
                .filter(|at| columns.wet(*at));
            cells.extend(wet.map(|at| (at, water)));
        } else {
            for y in (lowest..=surface).rev() {
                if !columns.open([x, y, z]) {
                    break;
                }
                cells.insert([x, y, z], water);
            }
        }
    }
    let op = if input.remove { Op::Carve } else { Op::Fill(water) };
    let edit = brush(op, &cells).ok_or(if input.remove {
        "there is no water there"
    } else {
        "there is no room for water there"
    })?;
    hands.run(session, input.site, vec![edit])?;
    Ok(())
}
