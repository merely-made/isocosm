pub fn app_css() -> String {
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
.overlay-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; }
.overlay-title { font-size: 16px; font-weight: bold; color: #e8ebf2; }
.overlay-actions { display: flex; gap: 6px; }
"#,
    );
    css.push_str(crate::table_map::page::panels::CSS);
    css.push_str(crate::table_map::page::panels::form::CSS);
    css.push_str(crate::table_map::page::panels::sheet::CSS);
    css.push_str(crate::table_map::page::CSS);
    css.push_str(crate::world_editor::CSS);
    css.push_str(crate::start::CSS);
    css.push_str(crate::fields::CSS);
    use isomere::{Seeds, Srgb};
    let seeds = Seeds::anchors(
        Srgb::rgb(0x14,0x16,0x1d), Srgb::rgb(0xcf,0xd3,0xdd),
        Srgb::rgb(0x99,0xa5,0xb9), Srgb::rgb(0x72,0xc1,0xa4),
    );
    css.push_str(r#"
.app { background-color: var(--isomere-background); color: var(--isomere-ink); }
.map-side, .campaign-panel { background-color: var(--isomere-panel); color: var(--isomere-ink); }
.campaign-card { background-color: var(--isomere-card); border-color: var(--isomere-card-border); }
.campaign-tab-selected, .campaign-tab-selected:hover, .campaign-action, .campaign-action:hover { background-color: var(--isomere-accent); color: var(--isomere-accent-ink); }
.campaign-action-help { color: var(--isomere-help); }
"#);
    isomere::sheet(&seeds,&css)
}
