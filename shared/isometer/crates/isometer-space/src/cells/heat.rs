use super::{BRICK, CellRules, SOLID, Window, cell_of, step};

pub const EMIT_ZERO: u16 = 255;

pub const IGNITE: &str = "ignite";

pub fn ignition_draw(seed: u64, cell: [i64; 3], tick: u64) -> u8 {
    let v = crate::draw(
        seed,
        IGNITE,
        &[cell[0] as u64, cell[1] as u64, cell[2] as u64, tick],
    );
    (v & 0xff) as u8
}

pub(crate) fn chance(past: u8) -> u32 {
    (32 + 32 * u32::from(past)).min(256)
}

pub fn spread(w: &mut Window, r: &CellRules, seed: u64, tick: u64) -> Vec<usize> {
    let n = w.heat.len();
    let mut heat = vec![0u8; n];
    let mut burning = vec![0u8; n];
    let mut caught = Vec::new();
    for c in 0..n {
        let around: u32 = (0..6)
            .map(|d| step(w, c, d).map_or(0, |m| u32::from(w.heat[m])))
            .sum();
        let mut h = (2 * u32::from(w.heat[c]) + around) / 8;
        let m = w.material[c];
        let solid = w.ground[c] == SOLID;
        let ignition = if solid {
            r.ignition.get(usize::from(m)).copied().flatten()
        } else {
            None
        };
        let lit = w.burning[c] != 0 && ignition.is_some();
        if lit {
            h += u32::from(r.burn_heat.get(usize::from(m)).copied().unwrap_or(0));
        }
        h += u32::from(w.emit[c]);
        let h = h
            .saturating_sub(u32::from(EMIT_ZERO))
            .min(255)
            .saturating_sub(u32::from(r.cooling)) as u8;
        heat[c] = h;
        let held = lit && ignition.is_some_and(|at| h >= at);
        let catches = !lit
            && ignition.is_some_and(|at| {
                h >= at
                    && u32::from(ignition_draw(
                        seed,
                        cell_of(w.bricks[c / BRICK], c % BRICK),
                        tick,
                    )) < chance(h - at)
            });
        if catches {
            caught.push(c);
        }
        burning[c] = u8::from(held || catches);
    }
    w.heat = heat;
    w.burning = burning;
    caught
}
