use cambium::{AnyView, DetailRow, DetailSection, GenetCtx, GenetElement, detail_panel, el, text};

pub mod follow;
pub mod part;

pub use follow::{
    Follow, Lost, MAX_DISCOVERY_NAMES, MAX_PART_ROWS, follow_of, lost_of, lost_words, role_word,
};
pub use part::{PartInspection, PartReading, part_of, part_of_with_terms};

pub type DevChild = Box<dyn AnyView<Dev, (), GenetCtx, GenetElement>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dev {
    pub running: bool,
    pub speed: &'static str,
    pub tick: u64,
    pub manual_steps: u64,
    pub follow: Option<Follow>,
    pub lost: Option<Lost>,
    pub inspection: Option<PartInspection>,
}

pub fn dev_root(dev: &Dev) -> DevChild {
    let mut sections = vec![DetailSection::new(
        "dev",
        vec![
            DetailRow::new("state", if dev.running { "running" } else { "paused" }),
            DetailRow::new("speed", dev.speed),
            DetailRow::new("tick", dev.tick.to_string()),
            DetailRow::new("stepped", dev.manual_steps.to_string()),
        ],
    )];
    if let Some(inspection) = &dev.inspection {
        sections.push(DetailSection::new(
            "part inspection (dev truth)",
            inspection_rows(inspection),
        ));
    } else if let Some(follow) = &dev.follow {
        sections.push(DetailSection::new("follow", follow_rows(follow)));
    }

    let panel: DevChild = Box::new(detail_panel::<Dev, ()>(&sections));
    let mut children: Vec<DevChild> = vec![panel];
    if let Some(lost) = dev.lost {
        children.push(Box::new(
            el::<_, Dev, ()>("div", text(follow::lost_words(lost))).attr("class", "dev-notice"),
        ));
    }
    Box::new(el::<_, Dev, ()>("div", children).attr("class", "dev"))
}

fn inspection_rows(inspection: &PartInspection) -> Vec<DetailRow> {
    let keys = || DetailRow::new("keys", "I close, J/L part, N/B follow, U clear");
    let Some(reading) = &inspection.reading else {
        return vec![
            DetailRow::new(
                "selection",
                inspection.notice.as_deref().unwrap_or("unknown"),
            ),
            keys(),
        ];
    };
    vec![
        DetailRow::new("organism", reading.organism.clone()),
        DetailRow::new("part", reading.id.clone()),
        DetailRow::new("role", reading.role.clone()),
        DetailRow::new("process", reading.process.clone()),
        DetailRow::new("intake", reading.intake.clone()),
        DetailRow::new("diet", reading.feeding.clone()),
        DetailRow::new("condition", reading.condition.clone()),
        DetailRow::new("discovered", reading.discovery_condition.clone()),
        DetailRow::new("history", reading.history_event.clone()),
        DetailRow::new("lineage", reading.lineage.clone()),
        DetailRow::new("donor", reading.donor.clone()),
        DetailRow::new("scruple", reading.scruple.clone()),
        keys(),
    ]
}

fn follow_rows(follow: &Follow) -> Vec<DetailRow> {
    let mut rows = vec![
        DetailRow::new("id", follow.id.clone()),
        DetailRow::new("species", follow.species.clone()),
        DetailRow::new("at", follow.at.clone()),
        DetailRow::new("reserve", follow.reserve.clone()),
        DetailRow::new("substance", follow.substance.clone()),
        DetailRow::new("flows", follow.flows.clone()),
        DetailRow::new("window", follow.window.clone()),
        DetailRow::new("revision", follow.revision.clone()),
        DetailRow::new("discovered", follow.discovered.clone()),
        DetailRow::new("parts", follow.parts.clone()),
    ];
    for (key, value) in &follow.part_rows {
        rows.push(DetailRow::new(key.clone(), value.clone()));
    }
    if follow.more_parts > 0 {
        rows.push(DetailRow::new(
            "more",
            format!("+{} parts", follow.more_parts),
        ));
    }
    rows
}

pub fn dev_css() -> &'static str {
    r#"
.dev {
    width: 276px;
    padding: 10px 12px;
    background-color: #10141aee;
    color: #dfe6dd;
    font-family: sans-serif;
    font-size: 12px;
}
.detail-section-title {
    color: #8fa08c;
    font-size: 11px;
    margin-bottom: 3px;
}
.detail-row { margin-bottom: 1px; }
.detail-key { color: #8fa08c; }
.detail-value { color: #eaf2e6; font-weight: bold; margin-left: 6px; }
.dev-notice {
    margin-top: 6px;
    color: #e2a06a;
    font-size: 12px;
}
"#
}

