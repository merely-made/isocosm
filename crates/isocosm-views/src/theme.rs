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
.overlay-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; }
.overlay-title { font-size: 16px; font-weight: bold; color: #e8ebf2; }
.overlay-actions { display: flex; gap: 6px; }
.vtt-page { z-index: 1000004; }
"#,
    );
    css.push_str(crate::vtt_page::CSS);
    css.push_str(crate::vtt_page::form::CSS);
    css.push_str(crate::vtt_page::sheet::CSS);
    css.push_str(crate::vtt_page::BOARD_CSS);
    css.push_str(crate::table_map::page::CSS);
    css.push_str(crate::start::CSS);
    css.push_str(crate::fields::CSS);
    css
}
