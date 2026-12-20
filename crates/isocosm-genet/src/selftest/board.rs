use super::*;

impl App {
    pub(crate) fn maybe_select_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.select_selftest || self.select_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|started| started.elapsed() > Duration::from_secs(3))
        {
            return;
        }
        self.select_fired = true;

        let ui = ctx.runner.state();
        let Some((local, at, elevation)) = raised_probe(ui) else {
            eprintln!("[isocosm] select selftest: no raised ground is on screen");
            return;
        };
        let flat = ui
            .geo
            .screen_to_tile((local.0 - ui.camera.0, local.1 - ui.camera.1));
        eprintln!(
            "[isocosm] select selftest: pressing pane {local:?}; the board shows {at:?} at \
             height {elevation}, the flat-ground inverse would say {flat:?}"
        );
        let (x, y) = (PANEL_W + local.0, local.1);
        ctx.pointer.push(HostPointer::Moved(x, y));
        ctx.pointer.push(HostPointer::Press(x, y));
        ctx.pointer.push(HostPointer::Release(x, y));

        let Some((token_local, id)) = token_probe(ui) else {
            eprintln!("[isocosm] select selftest: no token is on screen");
            return;
        };
        eprintln!(
            "[isocosm] select selftest: right press on token {} at pane {token_local:?}",
            id.0
        );
        let (tx, ty) = (PANEL_W + token_local.0, token_local.1);
        ctx.pointer.push(HostPointer::Moved(tx, ty));
        ctx.pointer.push(HostPointer::SecondaryPress(tx, ty));
    }
}

fn token_probe(ui: &UiState) -> Option<((f32, f32), TokenId)> {
    probe(ui, |pick| match pick {
        isocosm_views::BoardPick::Token(id) => Some(id),
        _ => None,
    })
}

fn raised_probe(ui: &UiState) -> Option<((f32, f32), TileCoord, i32)> {
    probe(ui, |pick| match pick {
        isocosm_views::BoardPick::Tile {
            at,
            elevation,
            top: true,
        } if elevation > 0 && open_ground(ui, at) => Some((at, elevation)),
        _ => None,
    })
    .map(|(local, (at, elevation))| (local, at, elevation))
}

fn open_ground(ui: &UiState, at: TileCoord) -> bool {
    if ui.map.tokens.iter().any(|token| token.at == at) {
        return false;
    }
    let propped = |(col, row): TileCoord| {
        ui.map
            .props
            .get(col.max(0) as u32, row.max(0) as u32)
            .is_some_and(|kind| kind.0 != 0)
    };
    !(-2..=2).any(|dc| (-2..=2).any(|dr| propped((at.0 + dc, at.1 + dr))))
}

fn probe<T>(
    ui: &UiState,
    want: impl Fn(isocosm_views::BoardPick) -> Option<T>,
) -> Option<((f32, f32), T)> {
    let (w, h) = ui.viewport;
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    const STEPS: u32 = 96;
    for iy in 0..STEPS {
        for ix in 0..STEPS {
            let local = (
                (ix as f32 + 0.5) * w / STEPS as f32,
                (iy as f32 + 0.5) * h / STEPS as f32,
            );
            if let Some(found) = ui.board_at(local).and_then(&want) {
                return Some((local, found));
            }
        }
    }
    None
}
