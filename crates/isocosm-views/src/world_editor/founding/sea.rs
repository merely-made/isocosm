// SPDX-License-Identifier: MPL-2.0
use super::Session;

pub(super) fn sea_height(session: &Session) -> i64 {
    let genesis = session.sim.genesis();
    let Some(skeleton) = &genesis.rules.skeleton else {
        return 0;
    };
    genesis
        .sites
        .values()
        .next()
        .and_then(|site| site.conditions.get(&skeleton.water))
        .copied()
        .unwrap_or(0)
}

pub(super) fn flooded(session: &Session) -> String {
    let genesis = session.sim.genesis();
    let detail = if genesis.grid().is_some_and(|grid| {
        u64::from(grid.width) * u64::from(grid.height) > genesis.sites.len() as u64
    }) {
        1
    } else {
        2048
    };
    match cosmograph::map::SeaArea::founding(genesis, detail) {
        Ok(area) => {
            let metres = genesis.world.base_unit_micrometres as f64 / 1_000_000.0;
            let show = |wet: u128| {
                format!(
                    "{:.3} m² ({:.2}%)",
                    wet as f64 * metres * metres,
                    100.0 * wet as f64 / area.total as f64
                )
            };
            let [lo, hi] = area.wet;
            let water = if lo == hi {
                show(lo)
            } else {
                format!("estimate between {} and {}", show(lo), show(hi))
            };
            format!(
                "Last projection: sea at {} cells ({:.3} m), flooded {water}",
                area.height,
                area.height as f64 * metres
            )
        },
        Err(reason) => format!("Flooded area unavailable: {reason}"),
    }
}
