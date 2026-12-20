use isometer::core::PartId;
use eponym_play::identity::SubjectId;
use eponym_play::CanonRevisionCause;
use eponym_play::glyphs::ProvenanceKind;
use eponym_play::{
    AdhesiveResource, AdhesiveSurface, ArrestFallEnvironment, GameState, Item, ItemHoldingKind,
    ItemId, ItemKind, ItemLocation, MakerProvenance, SourceLineage,
    MOTION_SCALE, SubjectSheet, SubjectSheetInput, TechniqueInputs, TechniqueKnowledge,
};

use super::SessionApp;

pub(super) fn subject_sheet(
    game: &GameState,
    subject: SubjectId,
    selected_part: Option<PartId>,
) -> Option<SubjectSheet> {
    let record = game.anatomies().get(subject)?;
    let body = game.bodies().get(subject)?;
    let knowledge = TechniqueKnowledge {
        subject,
        learned: Vec::new(),
    };
    let inputs = TechniqueInputs {
        occupied_parts: Vec::new(),
        part_capabilities: Vec::new(),
        equipment: Vec::new(),
        resources: Vec::new(),
        environment: ArrestFallEnvironment {
            support_present: false,
            support_distance_voxels: 0,
            arrest_load_mg: 0,
            support_load_capacity_mg: 0,
            adhesive_surface: AdhesiveSurface::Unsuitable,
            adhesive_resource: AdhesiveResource::Exhausted,
        },
    };
    let mut sheet = SubjectSheet::from_input(SubjectSheetInput {
        subject,
        revision: record.revision,
        current_revision: body.revision,
        body: &record.document,
        knowledge: &knowledge,
        inputs: &inputs,
        part_names: eponym_play::fixtures::three_lives::PART_NAMES,
        selected_part,
    });
    sheet.actions.clear();
    sheet.resources.clear();
    sheet.global_blockers.clear();
    if record.revision != body.revision {
        sheet.global_blockers.push(format!(
            "Detailed anatomy revision {} is stale; current body revision is {}. Reconcile before attaching equipment.",
            record.revision.0, body.revision.0
        ));
    }
    if !body.alive() {
        sheet
            .global_blockers
            .push("The played subject is dead; this sheet is read-only.".to_owned());
    }
    Some(sheet)
}

pub(super) struct Carried {
    pub item: eponym_play::ItemId,
    pub kind: ItemKind,
    pub attached: Option<PartId>,
}

impl SessionApp {
    pub(super) fn sheet(&self) -> Option<SubjectSheet> {
        let model = self.model.borrow();
        let played = model.played();
        subject_sheet(
            model.game(),
            played,
            self.selected
                .and_then(|(subject, part)| (subject == played).then_some(part)),
        )
    }

    pub(super) fn carried(&self) -> Vec<Carried> {
        let model = self.model.borrow();
        let played = model.game().played().unwrap_or(model.session().control().played());
        model
            .game()
            .items()
            .carried_by(played)
            .map(|item| Carried {
                item: item.id,
                kind: item.kind,
                attached: match item.location {
                    ItemLocation::Attached { part, .. } => Some(part),
                    _ => None,
                },
            })
            .collect()
    }

    pub(super) fn item_position(&self) -> Option<[i32; 3]> {
        let model = self.model.borrow();
        let game = model.game();
        let played = game.played().unwrap_or(model.session().control().played());
        game.bodies().get(played).filter(|body| body.alive())?;
        model.drawn_position(played)
    }

    pub(super) fn nearby_items(&self) -> Vec<Item> {
        let Some(at) = self.item_position() else { return Vec::new(); };
        self.model.borrow().game().items().at(at).copied().collect()
    }

    pub(super) fn item_details(&self, id: ItemId) -> Vec<String> {
        let model = self.model.borrow();
        let reading = match model.game().item_reading(id) {
            Ok(reading) => reading,
            Err(why) => return vec![format!("Item record unavailable: {why:?}")],
        };
        let mut rows = vec![format!("Recorded matter: {} mg", reading.matter_mass_mg),
            format!("Item lineage: {}", item_source(&reading.lineage))];
        if let Some(source) = &reading.born_from {
            rows.push(format!("Origin lineage: {}", item_source(source)));
        }
        rows.push(match &reading.maker {
            MakerProvenance::NotDeclared => "Maker not recorded".into(),
            MakerProvenance::Known { entity, .. } => format!("Maker: entity {entity}"),
            MakerProvenance::Missing { entity } => format!("Maker record unavailable: entity {entity}"),
        });
        for held in reading.holdings {
            rows.push(match held.kind {
                ItemHoldingKind::Matter { source, .. } | ItemHoldingKind::SpreadMatter { source } =>
                    format!("{}: {} mg; source {}", held.account, held.amount, item_source(&source)),
                ItemHoldingKind::NonMatter(_) => format!("{}: {} (non-matter)", held.account, held.amount),
                ItemHoldingKind::Unknown => format!("{}: {}; definition unavailable", held.account, held.amount),
            });
        }
        rows
    }

    pub(super) fn attachable_parts(&self) -> Vec<PartId> {
        let model = self.model.borrow();
        let played = model.played();
        model
            .game()
            .anatomies()
            .get(played)
            .map(|record| {
                record
                    .document
                    .parts
                    .iter()
                    .filter(|part| !part.severed && part.attachment.is_some())
                    .map(|part| part.id)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) fn status_lines(&self) -> Vec<String> {
        let model = self.model.borrow();
        let game = model.game();
        let played = model.played();
        let mut lines: Vec<String> = self.status.clone();
        match model.action().and_then(|action| action.action()) {
            Some(action) => {
                lines.push(format!(
                    "Action: {:?}  started={}  last_tick={}",
                    action.direction, action.started_at.0, action.last_tick.0
                ));
                for (part, contribution) in &action.contributors {
                    lines.push(format!(
                        "Part {}: {:?}, charge={}, node={}",
                        part.0, contribution.state, contribution.charge, contribution.node.0
                    ));
                }
            },
            None => lines.push("Action: idle".into()),
        }
        lines.push(format!("View: {}", model.view.name()));
        if let Some(line) = self.round_line() {
            lines.push(line);
        }
        if let Some(pose) = model.drawn_pose(played) {
            let at = pose.position.map(|v| v as f64 / MOTION_SCALE as f64);
            lines.push(format!(
                "Position {:.3}, {:.3}, {:.3}; step={} grounded={}",
                at[0], at[1], at[2], pose.step, pose.grounded
            ));
        }
        match game.movement_projection(played) {
            Ok(Some(projection)) => lines.push(format!(
                "Movement supports {}/{}; speed {:.2} voxels/s; clearance {:.2} wide x {:.2} high",
                projection.active_supports.len(),
                projection.declared_supports,
                projection.speed as f64 / MOTION_SCALE as f64,
                2.0 * projection.envelope.half_width as f64 / MOTION_SCALE as f64,
                projection.envelope.height as f64 / MOTION_SCALE as f64,
            )),
            Ok(None) => lines.push("Movement: legacy stance profile".into()),
            Err(error) => lines.push(format!("Movement support unavailable: {error:?}")),
        }
        drop(model);
        lines.extend(self.target_lines());
        lines
    }

    fn target_lines(&self) -> Vec<String> {
        let model = self.model.borrow();
        let game = model.game();
        let played = model.played();
        let Some(body) = game.bodies().get(self.target) else {
            return vec!["Target unavailable".into()];
        };
        let anatomy = game
            .current_anatomy(self.target)
            .ok()
            .or_else(|| game.anatomies().get(self.target));
        let parts = anatomy
            .map(|record| {
                record
                    .document
                    .parts
                    .iter()
                    .map(|part| {
                        format!(
                            "{}:{}",
                            part.id.0,
                            if part.severed { "severed" } else { "intact" }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_else(|| "stale anatomy".into());
        let item = game
            .items()
            .get(self.target_item)
            .map(|item| format!("{:?}", item.location))
            .unwrap_or_else(|| "missing".into());
        vec![
            format!(
                "Player at {:?}; vitality={} wound={} dressings={} lost parts={}",
                model.drawn_position(played),
                game.bodies().get(played).map_or(0, |body| body.vitality),
                game.bodies().get(played).map_or(0, |body| body.wound),
                game.items()
                    .carried_by(played)
                    .filter(|item| item.kind == ItemKind::Dressing)
                    .count(),
                game.anatomies().get(played).map_or(0, |record| record
                    .document
                    .parts
                    .iter()
                    .filter(|part| part.severed)
                    .count())
            ),
            format!(
                "Target {} at {:?}; vitality={} {}",
                body.name.as_ref().map_or("unnamed", |name| name.as_str()),
                model.drawn_position(self.target),
                body.vitality,
                body.died_at.map_or("alive", |_| "dead")
            ),
            format!("Target parts: {parts}"),
            format!("Target item {}: {item}", self.target_item.0),
        ]
    }

    pub(super) fn selection_line(&self) -> String {
        match self.selected {
            Some((subject, part)) => format!("Selected subject {} part {}", subject.0, part.0),
            None => "Nothing selected. Click a body in the scene, or a part button.".to_owned(),
        }
    }

    pub(super) fn played(&self) -> SubjectId {
        self.model.borrow().played()
    }
}

fn item_source(source: &SourceLineage) -> String {
    match source {
        SourceLineage::Known { lineage, .. } => lineage.clone(),
        SourceLineage::Missing { lineage } => format!("{lineage} (record unavailable)"),
        SourceLineage::Unresolved => "unresolved".into(),
    }
}

pub(super) struct JournalRow {
    pub glyph: String,
    pub display: String,
    pub effect: String,
    pub live_effect: Option<String>,
    pub cause: Option<String>,
    pub kind: String,
    pub tick: u64,
}

impl SessionApp {
    pub(super) fn journal(&self) -> Vec<JournalRow> {
        let Some(reading) = self.glyphs.as_ref() else {
            return Vec::new();
        };
        let canon = reading.canon();
        let cause = reading.revision().map(|live| describe_cause(&live.cause));
        reading
            .journey()
            .acquisitions()
            .iter()
            .map(|acquisition| JournalRow {
                glyph: acquisition.glyph.clone(),
                display: canon
                    .spec()
                    .glyphs
                    .iter()
                    .find(|glyph| glyph.id == acquisition.glyph)
                    .map(|glyph| glyph.display.clone())
                    .unwrap_or_default(),
                effect: canon
                    .effect(&acquisition.glyph)
                    .unwrap_or("unknown")
                    .to_owned(),
                live_effect: reading
                    .live_effect(&acquisition.glyph)
                    .filter(|live| Some(*live) != canon.effect(&acquisition.glyph))
                    .map(str::to_owned),
                cause: cause.clone(),
                kind: match &acquisition.provenance.kind {
                    ProvenanceKind::Custom(kind) => kind.clone(),
                    other => format!("{other:?}").to_lowercase(),
                },
                tick: acquisition.tick,
            })
            .collect()
    }

    pub(super) fn journal_summary(&self) -> String {
        let Some(reading) = self.glyphs.as_ref() else {
            return "Acquisition journal unavailable.".to_owned();
        };
        let eligibility = reading.eligibility();
        format!(
            "{} of {} acquired · {} evidence records · {}{}",
            reading.journey().acquisitions().len(),
            reading.canon().spec().glyphs.len(),
            reading.records().len(),
            if eligibility.complete {
                "canon complete"
            } else {
                "canon incomplete"
            },
            if reading.ended() { " · ended" } else { "" }
        )
    }

    pub(super) fn canon_revision(&self) -> Option<u64> {
        Some(self.glyphs.as_ref()?.live_canon().spec().revision)
    }

    pub(super) fn last_live_effect(&self) -> Option<String> {
        let reading = self.glyphs.as_ref()?;
        reading.live_effect(&self.last_glyph()?).map(str::to_owned)
    }

    pub(super) fn last_glyph(&self) -> Option<String> {
        self.glyphs
            .as_ref()?
            .journey()
            .acquisitions()
            .last()
            .map(|acquisition| acquisition.glyph.clone())
    }
}

fn describe_cause(cause: &CanonRevisionCause) -> String {
    match cause {
        CanonRevisionCause::Period {
            metric_id,
            end_tick,
        } => format!("period {metric_id} ended tick {}", end_tick.0),
        CanonRevisionCause::Promotion { promotion_id, .. } => format!("promotion {promotion_id}"),
        CanonRevisionCause::Authored { label } => format!("authored {label}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eponym_play::GameIntent;
    use eponym_play::fixtures::session as session_fixture;

    fn played_game() -> (GameState, SubjectId) {
        let fixture = session_fixture::timed_action_world_solving(eponym_motion::SOLVER);
        let played = fixture.keeper;
        (fixture.action.session().game().clone(), played)
    }

    fn fall(game: &mut GameState, subject: SubjectId, distance: i32) {
        let tick = game.next_tick();
        game.apply(GameIntent::Fall {
            tick,
            subject,
            distance,
        })
        .expect("a fall is an accepted world fact");
    }

    #[test]
    fn the_sheet_keeps_admitted_geometry_without_inventing_abilities() {
        let (game, played) = played_game();
        let admitted = game.anatomies().get(played).expect("admitted anatomy");
        let sheet = subject_sheet(&game, played, None).expect("sheet for the played subject");

        assert_eq!(sheet.subject, played);
        assert_eq!(sheet.revision, admitted.revision);
        assert_eq!(sheet.parts.len(), admitted.document.parts.len());
        assert!(sheet.parts.iter().all(|part| part.bounds.is_some()));
        assert!(sheet.parts.iter().all(|part| part.capabilities.is_empty()));
        assert!(sheet.learned.is_empty());
        assert!(sheet.actions.is_empty());
        assert!(sheet.resources.is_empty());
        assert!(sheet.global_blockers.is_empty());
    }

    #[test]
    fn a_reconciled_severance_shows_on_the_sheet_and_clears_the_blocker() {
        let mut fixture = session_fixture::timed_action_world_solving(eponym_motion::SOLVER);
        let severed = fixture.sever_target_limb();
        assert!(!severed.is_empty(), "the fixture volley severs a limb");
        let game = fixture.action.session().game();

        let sheet = subject_sheet(game, fixture.target, None).expect("sheet");
        for cut in &severed {
            assert!(
                sheet
                    .parts
                    .iter()
                    .any(|part| part.id == *cut && part.severed)
            );
        }
        assert!(sheet.global_blockers.is_empty());
    }

    #[test]
    fn a_dead_subject_stays_inspectable_and_says_so() {
        let (mut game, played) = played_game();
        fall(&mut game, played, 200);
        assert!(!game.bodies().get(played).expect("body").alive());

        let sheet = subject_sheet(&game, played, None).expect("sheet");
        assert!(!sheet.parts.is_empty());
        assert!(
            sheet
                .global_blockers
                .iter()
                .any(|line| line.contains("dead"))
        );
    }
}
