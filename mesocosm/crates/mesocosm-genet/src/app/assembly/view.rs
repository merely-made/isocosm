use super::{LEAF, MAP, State};
use cambium::{AnyView, GenetCtx, GenetElement, Keyed, clickable, el, focusable, lens, text};

#[cfg(test)]
mod tests;

pub(super) type Child = Box<dyn AnyView<State, (), GenetCtx, GenetElement>>;
pub(super) type Logic = fn(&State) -> Child;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum PanelKey {
    Map,
    Vitals,
    Insides,
    ShowInsides,
    Board,
    NextOffer,
    CommitOffer,
    KeepLine,
    Watch,
    Question,
    NextChoice,
    Answer,
    CloseHints,
    TakeBody,
    EditFounding,
    Inspector(u64, Option<(u64, u32)>),
}

impl PanelKey {
    fn name(self) -> &'static str {
        match self {
            Self::Map => "map",
            Self::Vitals => "vitals",
            Self::Insides => "insides",
            Self::ShowInsides => "show-insides",
            Self::Board => "board",
            Self::NextOffer => "next-offer",
            Self::CommitOffer => "commit-offer",
            Self::KeepLine => "keep-line",
            Self::Watch => "watch",
            Self::Question => "question",
            Self::NextChoice => "next-choice",
            Self::Answer => "answer",
            Self::CloseHints => "close-hints",
            Self::TakeBody => "take-body",
            Self::EditFounding => "edit-founding",
            Self::Inspector(..) => "inspector",
        }
    }
}

fn inspector_key(state: &State) -> PanelKey {
    PanelKey::Inspector(
        state.source_lifetime,
        state
            .host
            .inspection
            .selected
            .map(|part| (part.organism, part.part.0)),
    )
}

fn inspector(state: &State) -> (PanelKey, Child) {
    (
        inspector_key(state),
        Box::new(lens(
            |v: &mut mesocosm_views::Dev| mesocosm_views::dev_root(v),
            |s: &mut State| &mut s.dev,
        )),
    )
}

fn aside(panels: Vec<(PanelKey, Child)>) -> Child {
    let panels = panels
        .into_iter()
        .map(|(key, panel)| {
            let root: Child = Box::new(
                el("div", panel)
                    .attr("class", "aside-panel")
                    .attr("data-panel", key.name()),
            );
            (key, root)
        })
        .collect();
    Box::new(el("aside", Keyed::new(panels)))
}

fn button(label: &str, key: winit::keyboard::Key) -> Child {
    Box::new(focusable(clickable(
        el("button", text(label.to_owned())).attr("aria-label", label.to_owned()),
        move |s: &mut State, _| s.press(&key),
    )))
}

fn insides_button(shown: bool) -> Child {
    let label = if shown { "Hide its insides" } else { "Show its insides" };
    Box::new(focusable(clickable(
        el("button", text(label)).attr("aria-label", label),
        move |s: &mut State, _| {
            s.host.config.insides = !shown;
            s.refresh();
        },
    )))
}

fn insides_panel() -> Child {
    Box::new(lens(
        |v: &mut mesocosm_views::Insides| mesocosm_views::insides_root(v),
        |s: &mut State| &mut s.insides,
    ))
}

pub(super) fn root(state: &State) -> Child {
    let mut card = isomere::ViewportCard::new(
        LEAF,
        (
            state.host.config.width.saturating_sub(290).max(240),
            state.host.config.height.saturating_sub(110).max(160),
        ),
        "Terrarium",
    );
    card.style = Some(
        "display:block;width:calc(100vw - 290px);height:calc(100vh - 110px);min-width:240px;min-height:160px",
    );
    let viewport = isomere::viewport_card(
        &card,
        None,
        Some(|s: &mut State, e: cambium::PointerEvent| s.point(e)),
    );
    let mut readings: Vec<(PanelKey, Child)> = vec![
        (
            PanelKey::Map,
            Box::new(
                cambium::custom_leaf::<State, ()>(MAP, 160, 160)
                    .attr("role", "img")
                    .attr("aria-label", "World map"),
            ),
        ),
        (
            PanelKey::Vitals,
            Box::new(lens(
                |v: &mut mesocosm_views::Vitals| mesocosm_views::vitals_root(v),
                |s: &mut State| &mut s.vitals,
            )),
        ),
    ];
    if state.watching {
        readings.retain(|(key, _)| *key != PanelKey::Vitals);
    }
    if state.insides_offered {
        readings.push((PanelKey::ShowInsides, insides_button(state.host.config.insides)));
    }
    if state.insides_shown {
        readings.push((PanelKey::Insides, insides_panel()));
    }
    let mut panels: Vec<(PanelKey, Child)> = Vec::new();
    if state.can_watch {
        panels.push((PanelKey::Watch,
            button("Return to watching", winit::keyboard::Key::Character("w".into()))));
    }
    if state.review_open {
        panels.push((
            PanelKey::Board,
            Box::new(lens(
                |v: &mut mesocosm_views::Board| mesocosm_views::board_root(v),
                |s: &mut State| &mut s.board,
            )),
        ));
        panels.push((
            PanelKey::NextOffer,
            button(
                "Next offer",
                winit::keyboard::Key::Named(winit::keyboard::NamedKey::Tab),
            ),
        ));
        if state.board.commit.is_some() {
            panels.push((
                PanelKey::CommitOffer,
                button("Commit offer", winit::keyboard::Key::Character("r".into())),
            ));
        }
        panels.push((
            PanelKey::KeepLine,
            button(
                "Keep the line",
                winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter),
            ),
        ));
    }
    if state.question_open {
        let reading_root: fn(&mesocosm_views::Succession) -> mesocosm_views::SuccessionChild =
            if state.host.continuation_shown() {
                super::super::continuation::root
            } else if state.host.directing_open() {
                crate::directing::root
            } else {
                mesocosm_views::succession_root
            };
        panels.push((
            PanelKey::Question,
            Box::new(lens(
                move |v: &mut mesocosm_views::Succession| reading_root(v),
                |s: &mut State| &mut s.question,
            )),
        ));
        let choosing = state.host.continuation_shown() || state.host.directing_open();
        if choosing {
            panels.push((
                PanelKey::NextChoice,
                button(
                    "Next choice",
                    winit::keyboard::Key::Named(winit::keyboard::NamedKey::ArrowDown),
                ),
            ));
        }
        panels.push((
            PanelKey::Answer,
            button(
                if choosing {
                    "Use selected choice"
                } else {
                    "Carry on"
                },
                winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter),
            ),
        ));
        if state.host.directing_open() {
            panels.push((
                PanelKey::CloseHints,
                button(
                    "Close directions",
                    winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape),
                ),
            ));
        }
        if state.host.runtime.current_loop_phase() == Some(mesocosm_runtime::continuation::LoopPhase::NewWorldRequested) {
            panels.push((PanelKey::EditFounding,
                button("Open lineage editor", winit::keyboard::Key::Character("e".into()))));
        } else if state.question.take.is_some() && !state.watching {
            panels.push((
                PanelKey::TakeBody,
                button(
                    "Take offered body",
                    winit::keyboard::Key::Character("t".into()),
                ),
            ));
        }
    }
    if state.host.config.dev && state.host.inspection.open {
        panels.push(inspector(state));
    }
    panels.append(&mut readings);
    if state.host.config.dev && !state.host.inspection.open {
        panels.push(inspector(state));
    }
    let body = Box::new(
        el(
            "main",
            vec![
                Box::new(
                    el(
                        "div",
                        text(if let Some(passing) = state.host.runtime.passing_settings() {
                            let runtime = &state.host.runtime;
                            let sim = runtime.sim();
                            let elapsed = sim.state().tick.saturating_sub(sim.genesis().started);
                            let unit = sim.genesis().rules.tick_microseconds();
                            let year = cosmograph::rules::year_ticks(unit);
                            let day = cosmograph::rules::minutes_ticks(1440, unit);
                            let offset = sim.genesis().rules.sun.as_ref()
                                .map_or(0, |sun| u64::from(sun.start_hour % 24) * day / 24);
                            let calendar = elapsed + (sim.genesis().started % day + offset) % day;
                            let since = calendar % year;
                            let minute = (since % day) * 1440 / day;
                            let speed = if runtime.play_speed_held() || !passing.enabled { "Play speed held" }
                                else if runtime.passing() { "Time is passing" }
                                else { runtime.needs_you().map(|n| n.sentence()).unwrap_or("Play speed") };
                            let keys = if state.watching { "Watching · arrows pan · O overview" }
                                else { "E attend · S speciate · Z / V turn · Y view" };
                            let detail = runtime.travel_status().map(|v| format!("{v} · ")).unwrap_or_default();
                            let keys = if state.observations.is_empty() { keys } else { state.observations.as_str() };
                            format!("Year {} Day {} {:02}:{:02} · {detail}{speed} · ; hold speed · {keys}",
                                1 + calendar / year, 1 + since / day, minute / 60, minute % 60)
                        } else if state.watching {
                            format!("Watching · tick {} · ← → / Shift ↑ ↓ pan · + / − zoom · O overview · Z / V turn", state.tick_reading)
                        } else {
                            format!("tick {} · E / Space attend · S speciate · Z / V turn · Y view",
                                state.tick_reading)
                        }),
                    )
                    .attr("class", "status"),
                ) as Child,
                Box::new(el("div", vec![viewport, aside(panels)]).attr("class", "play")),
                Box::new(
                    el(
                        "div",
                        text(
                            state
                                .notice
                                .clone()
                                .or_else(|| state.error.clone())
                                .unwrap_or_default(),
                        ),
                    )
                    .attr("id", "viewport-error"),
                ),
            ],
        )
        .attr("class", "mesocosm"),
    );
    let title = if state.host.config.bench_world {
        "Mesocosm · Bench world"
    } else {
        "Mesocosm"
    };
    isomere::host::game_window("M", title, &state.commands, body)
}

pub(super) fn sheet() -> String {
    let mut css = String::from(
        "body{margin:0;background:#17211d;color:#e6eee8;font:14px sans-serif} .mesocosm{padding:12px} h1{font-size:18px;margin:0 0 8px} .play{display:flex;gap:12px;align-items:flex-start} aside{width:250px;max-height:calc(100vh - 110px);overflow:auto} .viewport{display:block;background:#050a07} button{padding:8px;margin:4px;color:#e6eee8;background:#304d3a;border:1px solid #668875} .status{margin:8px 0} #viewport-error{color:#ffb080} .board{max-width:250px}",
    );
    css.push_str(mesocosm_views::vitals_css());
    css.push_str(mesocosm_views::insides_css());
    css.push_str(mesocosm_views::board_css());
    css.push_str(mesocosm_views::succession_css());
    css.push_str(mesocosm_views::dev_css());
    css.push_str(".mesocosm{background:#17211d;color:#e6eee8;font:14px sans-serif;min-height:100%} .play aside{flex-shrink:0;min-width:0;max-width:250px;max-height:calc(100vh - 86px);overflow:auto} .aside-panel{display:contents} aside .board,aside .vitals,aside .insides,aside .dev,aside .checkpoint{box-sizing:border-box;width:250px;max-width:250px} aside .detail-row{white-space:normal;overflow-wrap:anywhere} aside .vitals .detail-value{display:block;margin-left:0}");
    isomere::host::game_window_sheet(css)
}
