mod kinds;
mod overlays;
mod tokens;
mod watchtower;

pub use kinds::tile_kind_colour;
pub(crate) use kinds::{BASE_TILE_KINDS, WATCHTOWER_TILE_KINDS, material_colour, tile_kind_css};
#[cfg(test)]
pub(crate) use overlays::SHROUD;
pub(crate) use overlays::{MARK_CHOSEN, MARK_TURN, PANE_GROUND, TILE_TINTS, hex_rgb, shrouded};
pub use tokens::class_css;
pub(crate) use tokens::{BOARD_BAKE, SPRITE_FIT};

pub const OVERLAY_Z: i32 = 1_000_000;

fn overlay_stack_css() -> String {
    format!(
        "\n/* Overlay stacking: see OVERLAY_Z. Board tiles carry an inline\n\
         z-index from depth_key, up to (2n-2)*64+257 on an n x n board. */\n\
.sheet {{ z-index: {z}; }}\n\
.storylet {{ z-index: {z}; }}\n\
.downtime {{ z-index: {z}; }}\n\
.compendium {{ z-index: {z}; }}\n\
.generator {{ z-index: {generator}; }}\n\
.governance {{ z-index: {governance}; }}\n\
.overmap {{ z-index: {overmap}; }}\n\
.vtt-page {{ z-index: {vtt}; }}\n\
/* The token menu and its dismissal layer ride above the panels: the layer\n\
   must intercept a press anywhere, including over an open panel. */\n\
.overlay-surface-dismiss-layer {{ z-index: {dismiss}; }}\n\
.command-menu {{ z-index: {menu}; }}\n",
        z = OVERLAY_Z,
        generator = OVERLAY_Z + 1,
        governance = OVERLAY_Z + 2,
        overmap = OVERLAY_Z + 3,
        vtt = OVERLAY_Z + 4,
        dismiss = OVERLAY_Z + 10,
        menu = OVERLAY_Z + 11,
    )
}

pub fn board_css() -> String {
    let mut css = String::from(
        r#"
.app {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    background-color: #14161d;
    color: #cfd3dd;
    font-family: sans-serif;
    font-size: 13px;
}
.side {
    width: 200px;
    height: 100%;
    padding: 14px;
    background-color: #1b1e27;
    overflow-y: auto;
}
.side-title {
    font-size: 18px;
    font-weight: bold;
    margin-bottom: 10px;
    color: #e8ebf2;
}
.side-line { margin-bottom: 4px; }
.side-strong { color: #ffd766; margin-top: 8px; }
.side-hint { color: #8b91a0; font-size: 12px; margin-top: 6px; }
.side-heading {
    color: #8b91a0;
    font-size: 11px;
    margin-top: 12px;
    margin-bottom: 4px;
}
.side-status { color: #9fd48a; font-size: 12px; margin-top: 10px; min-height: 14px; }

.side .disclosure-trigger {
    display: block;
    width: 100%;
    background-color: transparent; border: 0; padding: 0;
    color: #8b91a0;
    font-size: 11px;
    margin-top: 12px;
    margin-bottom: 4px;
}
.side .disclosure-trigger:hover { color: #cfd3dd; }
.side .disclosure-panel[hidden="true"] { display: none; }

.cmd-box { margin-top: 4px; }
.cmd-line {
    color: #ffd766;
    background-color: #23262f;
    font-size: 13px;
    padding: 3px 6px;
    margin-bottom: 2px;
}
.cmd-line [role="textbox"] {
    color: #ffd766;
    background-color: transparent;
    border: 0;
    padding: 0;
}
.cmd-line .field-caret { color: #fff0a3; }
.cmd-result { color: #b9c0cf; font-size: 12px; padding: 1px 6px; }
.character-field { align-items: center; gap: 8px; }
.character-name, .character-owner { display: flex; align-items: center; flex: 1; min-width: 0; height: 28px; box-sizing: border-box; padding: 3px 8px; background-color: #232734; border: 1px solid #46516a; margin: 4px 0; }
.character-name [role="textbox"], .character-owner [role="textbox"] { flex: 1; color: #e8ebf2; background-color: transparent; border: 0; padding: 0; font-size: 14px; }
.character-name .field-caret, .character-owner .field-caret { color: #9fd48a; }

.compose-line {
    color: #9fd48a;
    background-color: #23262f;
    font-size: 12px;
    padding: 3px 6px;
    margin-bottom: 2px;
}
.compose-line [role="textbox"] {
    color: #9fd48a;
    background-color: transparent;
    border: 0;
    padding: 0;
}
.compose-line .field-caret { color: #d6f2c4; }

.btn-row { display: flex; flex-wrap: wrap; }

.mode-grid .selection-bar { display: flex; flex-wrap: wrap; }
.mode-grid .selection-item {
    width: 33.333%;
    box-sizing: border-box;
    padding: 0 6px;
    border: 1px solid #1b1e27;
    background-color: #262b38;
    color: #cfd3dd;
    font-size: 12px;
}
.mode-grid .selection-item:hover { background-color: #323949; }
.mode-grid .selection-item.selected { background-color: #3d4666; color: #ffffff; }

.map-row .btn { margin-right: 3px; }

.dice-measure { display: flex; }
.dice-col { flex: 11; }
.measure-col { flex: 9; }
.dice-measure .btn { padding: 1px 3px; margin-right: 2px; }
.btn {
    padding: 3px 8px;
    margin-right: 4px;
    margin-bottom: 4px;
    background-color: #262b38;
    color: #cfd3dd;
    font-size: 12px;
}
.btn:hover { background-color: #323949; }
.btn-active { background-color: #3d4666; color: #ffffff; }
.btn-dim { color: #5b6070; }

.swatch-row { display: flex; flex-wrap: wrap; }
.swatch {
    width: 22px;
    height: 22px;
    margin-right: 4px;
    margin-bottom: 4px;
    background-color: #10131a;
}
.swatch-active { border: 2px solid #ffd766; }
.sprite-swatch {
    width: 24px;
    height: 36px;
    background-repeat: no-repeat;
    background-size: 100% 100%;
    image-rendering: pixelated;
    background-color: #10131a;
}

.turn-list { margin-bottom: 4px; }
.turn-row {
    display: flex;
    padding: 2px 4px;
    font-size: 12px;
}
.turn-row-active { background-color: #2c3347; }
.turn-row-selected { color: #9fd48a; }
.turn-label { flex: 1; }
.btn-mini { padding: 1px 6px; font-size: 11px; margin-bottom: 4px; }

.roll-log { margin-top: 4px; margin-bottom: 2px; }
.roll-line { color: #cfd3dd; font-size: 12px; margin-bottom: 2px; }

.marker {
    position: absolute;
    width: 28px;
    height: 14px;
    clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%);
}
.marker-turn { background-color: #ffd766; }
.marker-select { background-color: #7fd8a3; }

.token-flip { transform: translateX(24px) scaleX(-1); }

.sheet {
    position: absolute;
    left: 16px;
    top: 16px;
    width: 240px;
    padding: 12px;
    background-color: #1b1e27;
    border: 1px solid #3d4666;
    color: #cfd3dd;
    font-size: 13px;
}
.sheet-header { display: flex; margin-bottom: 8px; }
.sheet-title { flex: 1; font-size: 16px; font-weight: bold; color: #e8ebf2; }
.sheet-row { display: flex; margin-bottom: 3px; }
.sheet-field { flex: 1; }
.sheet-heading { color: #8b91a0; font-size: 11px; margin-top: 8px; margin-bottom: 4px; }
.sheet-mods { display: flex; flex-wrap: wrap; }
.sheet-mods .stat-row { min-width: 72px; font-size: 12px; margin-bottom: 2px; }
.sheet-actions { display: flex; flex-wrap: wrap; }

.command-menu {
    min-width: 100px;
    padding: 4px;
    background-color: #1b1e27;
    border: 1px solid #3d4666;
}
.command-item { padding: 4px 8px; color: #cfd3dd; font-size: 13px; cursor: pointer; }
.command-item:hover { background-color: #323949; }
.command-item.selected { background-color: #293243; box-shadow: inset 3px 0 0 #9fd48a; }
.command-item[aria-disabled="true"] { color: #6a7080; cursor: default; }
.command-item[aria-disabled="true"]:hover { background-color: transparent; }
.command-disabled-reason { color: #8a90a0; font-size: 11px; margin-left: 6px; }
.command-shortcut { color: #8a90a0; font-size: 11px; margin-left: 6px; }
.command-submenu-mark { color: #8a90a0; margin-left: 6px; }
.command-submenu {
    min-width: 100px;
    padding: 4px;
    background-color: #1b1e27;
    border: 1px solid #3d4666;
}

.pane {
    position: relative;
    flex: 1;
    overflow: hidden;
    background-color: #101218;
}
.board { position: absolute; }

.tile {
    position: absolute;
    width: 32px;
    height: 16px;
    clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%);
}
"#,
    );
    css.push_str(&tile_kind_css(BASE_TILE_KINDS));
    css.push_str(&tile_kind_css(WATCHTOWER_TILE_KINDS));
    css.push_str(
        r#"
.tile-face { position: absolute; }
.tile-face-left { background-color: #355f2b; }
.tile-face-right { background-color: #294d27; }

.tile-selected { background-color: #ffd766; }
.tile-selected.alt { background-color: #ffd766; }
.tile:hover { background-color: #ffe9a0; }
.tile-reach { background-color: #4a6ea8; }
.tile-reach.alt { background-color: #44669c; }
.tile-path { background-color: #7fa3d8; }
.tile-path.alt { background-color: #7fa3d8; }
.tile-template { background-color: #d98a4a; }
.tile-template.alt { background-color: #cf8040; }
.tile-door { background-color: #9a7bd8; }
.tile-door.alt { background-color: #8f70cc; }
.tile.tile-encounter { background-color: #b38b49; }
.tile.tile-encounter.alt { background-color: #a17b3e; }
.tile.tile-door.tile-encounter { background-color: #9a7bd8; }

.fog-shroud {
    position: absolute;
    width: 32px;
    height: 16px;
    clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%);
    background-color: rgba(8, 10, 16, 0.6);
}

.prop {
    position: absolute;
    width: 20px;
    height: 24px;
}
.prop-tree {
    background-color: #2d5b27;
    clip-path: polygon(50% 0%, 100% 78%, 62% 78%, 62% 100%, 38% 100%, 38% 78%, 0% 78%);
}

.beat {
    position: absolute;
    width: 24px;
    height: 36px;
}
.token {
    position: absolute;
    left: 0;
    top: 0;
    width: 24px;
    height: 36px;
    background-repeat: no-repeat;
    background-size: 100% 100%;
    image-rendering: pixelated;
}
.token-layer-effect-flame { box-shadow: 0 0 0 2px #e38a34, 0 -3px 0 #ffd766; }

.beat-down {
    transform: translate(6px, 10px);
    opacity: 0.55;
}

.cond-prone {
    transform: translate(4px, 6px);
    opacity: 0.8;
}

.beat-targetable { cursor: crosshair; }

.btn-attack { background-color: #5a2b2b; color: #ffd9d9; }
.btn-attack:hover { background-color: #7a3a3a; }
"#,
    );
    css.push_str(&tokens::voxel_token_css());
    css.push_str(crate::look::LOOK_CSS);
    css.push_str(watchtower::css());
    css.push_str(&force_css());
    css.push_str(COMPENDIUM_CSS);
    css.push_str(crate::vtt_page::CSS);
    css.push_str(crate::vtt_page::form::CSS);
    css.push_str(crate::vtt_page::sheet::CSS);
    css.push_str(crate::vtt_page::BOARD_CSS);
    css.push_str(crate::table_map::page::CSS);
    css.push_str(crate::start::CSS);
    css.push_str(crate::fields::CSS);
    css.push_str(cambium::GRAPH_CANVAS_SWATCH_CSS);
    css.push_str(GRAPH_CANVAS_SWATCH_PALETTE);
    css.push_str(&overlay_stack_css());
    css
}

const GRAPH_CANVAS_SWATCH_PALETTE: &str = r#"
.graph-canvas-swatch { background-color: #12151d; border-color: #2c3347; border-radius: 4px; }
.graph-canvas-swatch-node:focus-visible { outline-color: #9fd48a; }
.graph-canvas-swatch-label { color: #cfd3dd; font-size: 12px; }
.graph-canvas-swatch-label.selected { color: #9fd48a; }
.graph-canvas-swatch-label.hovered { color: #e8ebf2; }
"#;

fn force_css() -> String {
    let geo = isocosm_core::IsoGeometry::default();
    let mut css = String::from("\n/* Force beats: see force_css(). */\n");
    for (dcol, drow) in [
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
    ] {
        let dir = isocosm_core::compass((dcol, drow)).expect("unit step has a compass name");
        let dx = (dcol - drow) as f32 * (geo.tile_w / 2.0);
        let dy = (dcol + drow) as f32 * (geo.tile_h / 2.0);
        css.push_str(&format!(
            "\
@keyframes iso-stagger-{dir} {{
    0%   {{ transform: translate(0px, 0px); }}
    18%  {{ transform: translate({dx}px, {dy}px); }}
    55%  {{ transform: translate({dx}px, {dy}px); }}
    100% {{ transform: translate(0px, 0px); }}
}}
@keyframes iso-shoved-{dir} {{
    0%   {{ transform: translate({nx}px, {ny}px); }}
    100% {{ transform: translate(0px, 0px); }}
}}
.beat-staggered-{dir} {{ animation: iso-stagger-{dir} 1600ms ease-out; }}
.beat-shoved-{dir}    {{ animation: iso-shoved-{dir} 420ms ease-out; }}
",
            nx = -dx,
            ny = -dy,
        ));
    }
    css
}

const COMPENDIUM_CSS: &str = r#".compendium { position: absolute; left: 232px; top: 36px; width: 372px; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 10px 10px 12px; box-shadow: 0 8px 28px rgba(0,0,0,0.55); }
.generator { position: absolute; left: 232px; top: 36px; width: 372px; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 10px 10px 12px; box-shadow: 0 8px 28px rgba(0,0,0,0.55); }
.governance { position: absolute; left: 232px; top: 36px; width: 396px; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 10px 10px 12px; box-shadow: 0 8px 28px rgba(0,0,0,0.55); }
.overmap { position: absolute; left: 232px; top: 36px; width: 480px; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 10px 10px 12px; box-shadow: 0 8px 28px rgba(0,0,0,0.55); }
.storylet { position: absolute; left: 232px; top: 36px; width: 372px; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 10px 10px 12px; box-shadow: 0 8px 28px rgba(0,0,0,0.55); }
.downtime { position: absolute; left: 232px; top: 36px; width: 372px; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 10px 10px 12px; box-shadow: 0 8px 28px rgba(0,0,0,0.55); }
.overmap-graph { margin: 8px 0; }
.source-time { margin: 8px 0; padding: 7px 8px; border: 1px solid #343c52; border-radius: 3px; background-color: #151923; }
.source-time-label { margin-bottom: 5px; color: #aeb8cf; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; }
.source-time .slider-track { height: 8px; border-radius: 5px; background-color: #343c52; cursor: ew-resize; }
.source-time .slider-thumb { top: -3px; width: 14px; height: 14px; margin-left: -7px; border-radius: 50%; background-color: #86b7ff; box-shadow: 0 0 0 2px #151923; }
.overmap-controls { display: flex; gap: 6px; margin-top: 8px; }
.overmap-controls .selection-bar { display: flex; gap: 3px; flex-wrap: wrap; }
.overmap-controls .selection-item { padding: 3px 7px; background-color: #262b38; border: 1px solid #343c52; border-radius: 3px; font-size: 12px; }
.overmap-controls .selection-item.selected { background-color: #3d4666; color: #ffffff; }
.overmap-motion { margin: 8px 0; padding: 8px 0; border-top: 1px solid #343c52; }
.overmap-motion label { display: block; font-size: 12px; color: #aeb8cf; }
.overmap-motion .slider-track { height: 6px; margin: 7px 8px 12px; border-radius: 5px; background-color: #343c52; cursor: ew-resize; }
.overmap-motion .slider-thumb { top: -4px; width: 14px; height: 14px; margin-left: -7px; border-radius: 50%; background-color: #86b7ff; }
.overmap-motion [aria-disabled="true"] { opacity: 0.45; }
.generator-proposal { color: #e8ebf2; font-size: 14px; font-weight: bold; margin: 10px 0; }
.governance-row { padding: 8px; border-top: 1px solid #2c3347; cursor: pointer; }
.governance-row-selected { background-color: #293243; box-shadow: inset 3px 0 0 #9fd48a; }
.governance-moot { color: #e8ebf2; font-size: 13px; font-weight: bold; }
.governance-policy { color: #cfd3dd; font-size: 12px; margin-top: 2px; }
.governance-counts { color: #8a90a0; font-size: 11px; margin-top: 3px; }
.governance-restriction { color: #d6b36a; font-size: 11px; margin-top: 9px; }
.governance-actions { margin-top: 10px; }
.compendium-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; }
.compendium-title { font-size: 15px; font-weight: bold; color: #e8ebf2; }
.compendium-cell { font-size: 12px; color: #cfd3dd; white-space: nowrap; }
.grid { display: block; }
.grid-header-cell { display: flex; align-items: center; font-size: 11px; color: #8a90a0; font-weight: bold; cursor: pointer; padding-left: 6px; box-sizing: border-box; }
.grid-row-even { background-color: #1e222c; }
.grid-row-odd { background-color: #232734; }
.grid-cell { display: flex; align-items: center; padding-left: 6px; box-sizing: border-box; overflow: hidden; }
.compendium-link { color: #9fd48a; cursor: pointer; white-space: nowrap; }
.compendium-actions { display: flex; gap: 6px; }
.overlay-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; }
.overlay-title { font-size: 16px; font-weight: bold; color: #e8ebf2; }
.overlay-actions { display: flex; gap: 6px; }
.entry-sub { font-size: 12px; color: #8a90a0; font-style: italic; margin-bottom: 10px; }
.storylet-entry { color: #e8ebf2; font-size: 14px; margin: 8px 0; line-height: 1.35; }
.monster-stats { display: flex; flex-wrap: wrap; gap: 4px 18px; margin-bottom: 12px; }
.stat-row { font-size: 13px; }
.stat-label { color: #8a90a0; margin-right: 5px; }
.stat-val { color: #e8ebf2; font-weight: bold; }
.monster-abilities { display: flex; gap: 6px; margin-bottom: 12px; }
.abil { flex: 1; background-color: #232734; border-radius: 3px; padding: 5px 0; text-align: center; }
.abil-name { font-size: 10px; color: #8a90a0; }
.abil-score { font-size: 15px; color: #e8ebf2; font-weight: bold; }
.abil-mod { font-size: 11px; color: #9fd48a; }
.monster-actions { display: block; margin-bottom: 12px; }
.monster-action { margin-bottom: 7px; }
.action-name { font-size: 13px; color: #e8ebf2; font-weight: bold; }
.action-desc { font-size: 11px; color: #cfd3dd; }
.spawn-btn { display: inline-block; background-color: #2c6e49; color: #eaffea; padding: 7px 14px; border-radius: 4px; cursor: pointer; font-weight: bold; font-size: 13px; }
.tablist { display: flex; gap: 4px; margin-bottom: 8px; }
.tab { font-size: 12px; color: #8a90a0; background-color: #232734; padding: 4px 11px; border-radius: 3px; cursor: pointer; }
.tab.selected { color: #eef1f7; background-color: #31527a; }
.tab:focus-visible { outline: 1px solid #9fd48a; outline-offset: 1px; }
.entry-name { font-size: 16px; font-weight: bold; color: #e8ebf2; margin-bottom: 2px; }
.compendium-desc { font-size: 12px; color: #cfd3dd; line-height: 1.45; }
.search-field { display: flex; align-items: center; justify-content: space-between; background-color: #232734; border: 1px solid #2c3347; border-radius: 3px; padding: 5px 9px; margin-bottom: 8px; font-size: 12px; }
.search-field [role="textbox"] { flex: 1; color: #e8ebf2; background-color: transparent; border: 0; padding: 0; font-size: 12px; }
.search-field .field-caret { color: #9fd48a; }
.search-hint { color: #6a7080; font-style: italic; }
.search-clear { color: #8a90a0; cursor: pointer; }
"#;
