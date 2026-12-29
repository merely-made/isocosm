use cambium::{AnyView, DetailRow, DetailSection, GenetCtx, GenetElement, detail_panel, el, text};

pub type SuccessionChild = Box<dyn AnyView<Succession, (), GenetCtx, GenetElement>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Succession {
    pub headline: String,
    pub facts: Vec<(String, String)>,
    pub stay: String,
    pub take: Option<String>,
}

impl Succession {
    pub fn birth(parent: u64, offspring: u64, lineage: &str, offerable: bool) -> Self {
        Self {
            headline: "a birth".into(),
            facts: vec![
                ("parent".into(), format!("critter {parent}")),
                ("offspring".into(), format!("critter {offspring}")),
                (
                    "descent".into(),
                    format!("child of critter {parent}, {lineage}"),
                ),
            ],
            stay: "stay in the parent".into(),
            take: offerable.then(|| format!("recruit and follow critter {offspring}")),
        }
    }

    pub fn epoch(tick: u64, lineage: &str, turned: usize, committed: usize) -> Self {
        Self {
            headline: "the epoch is over".into(),
            facts: vec![
                ("boundary".into(), format!("at tick {tick}")),
                ("your line".into(), format!("{lineage}, yet to answer")),
                (
                    "the others".into(),
                    match turned {
                        0 => "no line had anything to weigh".to_string(),
                        1 => "one line took a turn".to_string(),
                        many => format!("{many} lines took turns"),
                    },
                ),
                (
                    "changed".into(),
                    match committed {
                        0 => "none of them changed".to_string(),
                        1 => "one committed a change".to_string(),
                        many => format!("{many} committed changes"),
                    },
                ),
            ],
            stay: "back to the terrarium".into(),
            take: None,
        }
    }

    pub fn loss(organism: u64, lineage: &str, heirs: usize, heir: Option<u64>) -> Self {
        Self {
            headline: "the body is gone".into(),
            facts: vec![
                ("was".into(), format!("critter {organism}, {lineage}")),
                (
                    "descendants".into(),
                    match heirs {
                        0 => "none living".to_string(),
                        1 => "one living".to_string(),
                        many => format!("{many} living"),
                    },
                ),
            ],
            stay: match heirs {
                0 => "look on".into(),
                _ => "let the line go".into(),
            },
            take: heir.map(|heir| format!("continue as critter {heir}")),
        }
    }
}

pub fn succession_root(state: &Succession) -> SuccessionChild {
    let rows = state
        .facts
        .iter()
        .map(|(key, value)| DetailRow::new(key.clone(), value.clone()))
        .collect();

    let mut children: Vec<SuccessionChild> = vec![
        Box::new(
            el::<_, Succession, ()>("div", text(state.headline.clone()))
                .attr("class", "checkpoint-headline"),
        ),
        Box::new(detail_panel::<Succession, ()>(&[DetailSection::new(
            "checkpoint",
            rows,
        )])),
    ];

    if let Some(take) = &state.take {
        children.push(Box::new(
            el::<_, Succession, ()>("div", text(format!("[T]  {take}")))
                .attr("class", "checkpoint-answer"),
        ));
    }
    children.push(Box::new(
        el::<_, Succession, ()>("div", text(format!("[Enter]  {}", state.stay)))
            .attr("class", "checkpoint-answer"),
    ));

    Box::new(el::<_, Succession, ()>("div", children).attr("class", "checkpoint"))
}

pub fn succession_css() -> &'static str {
    r#"
.checkpoint {
    width: 436px;
    padding: 14px 16px;
    background-color: #0d1116f2;
    color: #dfe6dd;
    font-family: sans-serif;
    font-size: 14px;
}
.checkpoint-headline {
    color: #e6d9a8;
    font-size: 18px;
    font-weight: bold;
    margin-bottom: 8px;
}
.detail-section-title {
    color: #8fa08c;
    font-size: 12px;
    margin-bottom: 4px;
}
.detail-row { margin-bottom: 3px; }
.detail-key { color: #8fa08c; }
.detail-value { color: #eaf2e6; margin-left: 8px; }
.checkpoint-answer {
    margin-top: 8px;
    color: #9fd08a;
    font-size: 14px;
}
"#
}

