//! The two module windows use ordinary access, including on the host.
//! Their domain actions are still admitted by the owning endpoint and
//! the same family commit gate. Table time is not a module action.
use super::*;
use eponym_play::endpoint as character;
use mesocosm_runtime::endpoint as lineage;

pub(super) fn module(id: &str) -> bool {
    matches!(id, lineage::SESSION | character::SESSION)
}
#[derive(Default)]
pub(super) struct Modes {
    seat: Option<ParticipantHandle>,
    lineage: Option<lineage::MesocosmEndpoint>,
    character: Option<character::EponymEndpoint>,
}

impl Modes {
    pub(super) fn project(
        &mut self,
        world: &World,
        seat: ParticipantHandle,
        views: &mut Vec<VttProjectionView>,
        snapshots: &mut BTreeMap<String, ProjectionSnapshot>,
    ) -> Result<(), String> {
        if self.seat != Some(seat) {
            *self = Self {
                seat: Some(seat),
                ..Default::default()
            };
        }
        let (living, played) = world.read_sections(|session, sections| {
            (
                session.sim.genesis().founding.is_some(),
                sections.contains_key(lineage::MODE),
            )
        })?;
        if !living {
            return Ok(());
        }
        macro_rules! panel {
            ($ep:ident,$make:path,$title:literal,$session:path,$unavailable:literal) => {{
                let result = (|| -> Result<_, String> {
                    if self.$ep.is_none() {
                        self.$ep = Some($make(world, seat)?);
                    }
                    let ep = self.$ep.as_mut().unwrap();
                    let offer = ep
                        .describe()
                        .projections
                        .into_iter()
                        .find(|p| p.request.session.0 == $session)
                        .ok_or("This mode is not offered.")?;
                    let snap = ep.snapshot(offer.request)?;
                    let mut view =
                        view::projection_view(&mut |r| ep.resource(r), $title, $session, &snap)?;
                    for card in &mut view.cards {
                        card.actions.retain(|a| {
                            matches!(
                                a.id.as_str(),
                                lineage::ANSWER | character::TAKE | character::REST
                            )
                        });
                        card.values
                            .retain(|v| !matches!(v.label.as_str(), "Body" | "Parts"));
                    }
                    // The map already carries the visible cast. A second row for
                    // every visible entity would bury the next-life controls.
                    view.cards
                        .retain(|c| !c.id.starts_with("body:") || !c.actions.is_empty());
                    snapshots.insert($session.into(), snap);
                    Ok(view)
                })();
                views.push(result.unwrap_or_else(|_| unavailable($session, $title, $unavailable)));
            }};
        }
        if played {
            panel!(
                lineage,
                lineage::MesocosmEndpoint::seated,
                "Lineage",
                lineage::SESSION,
                "This seat cannot review the saved lineage. Check the played member and pending inputs."
            );
        } else {
            views.push(unavailable(
                lineage::SESSION,
                "Lineage",
                "This world has no played lineage. Choose a home and residents on the Play page.",
            ));
        }
        panel!(
            character,
            character::EponymEndpoint::seated,
            "Character",
            character::SESSION,
            "This seat has no available character view."
        );
        Ok(())
    }

    pub(super) fn invoke(
        &mut self,
        seat: ParticipantHandle,
        invocation: IntentInvocation,
    ) -> Result<IntentResult, String> {
        if self.seat != Some(seat) {
            return Err("The active seat changed.".into());
        }
        match (invocation.session.0.as_str(), invocation.intent.as_str()) {
            (lineage::SESSION, lineage::ANSWER) => self
                .lineage
                .as_mut()
                .ok_or("No lineage open")?
                .invoke(invocation),
            (character::SESSION, character::TAKE | character::REST) => self
                .character
                .as_mut()
                .ok_or("No character open")?
                .invoke(invocation),
            _ => Err("Use the campaign time controls for this action.".into()),
        }
    }
}

fn unavailable(id: &str, label: &str, why: &str) -> VttProjectionView {
    VttProjectionView {
        id: id.into(),
        label: label.into(),
        epoch: 0,
        revision: 0,
        cards: vec![VttCardView {
            id: "unavailable".into(),
            title: why.into(),
            values: vec![],
            badges: vec![],
            actions: vec![],
        }],
    }
}

#[test]
fn module_readings_share_the_saved_turn_without_a_second_clock() -> Result<(), String> {
    use isocosm_native::founding::{BlankTable, CELLS_PER_SQUARE, PackSet};
    use mesocosm_runtime::{Founded, runtime::LineageStart};
    let founded = Founded::starter(1793177320550931600)?;
    let projection = Session::new(founded.genesis, Execution::Grouped)?;
    let entry = LineageStart::projection(&projection)?;
    let world = entry.projected_world();
    let runtime = entry.quick_play(world, 10)?;
    let site = runtime.critter().and_then(|id| {
        runtime
            .session()
            .sim
            .state()
            .population
            .get(id)
            .and_then(|e| e.resident_site())
    });
    let tick = runtime.session().sim.state().tick;
    let player = runtime.participant();
    let save = runtime.save_world()?;
    let edition = PackSet::bundled("5e-srd")?;
    let path = std::env::temp_dir().join(format!("living-modes-{}.cosm", std::process::id()));
    let mut table = FamilyTable::found(&path, || {
        let seated = BlankTable::projected(
            "Valley",
            &edition,
            save,
            Some(player),
            site,
            CELLS_PER_SQUARE,
        )?;
        let snapshot = World::with_sections(seated.session.clone(), seated.sections.clone()).save()?;
        mesocosm_runtime::Runtime::resume_world(snapshot, 10, None)?;
        Ok(seated)
    })?;
    for _ in 0..2 {
        let before = table.host.sequence();
        let views = table.projections()?;
        for (id, step) in [
            (lineage::SESSION, lineage::STEP),
            (character::SESSION, character::STEP),
        ] {
            let view = views.iter().find(|v| v.id == id).expect("mode tab");
            assert!(
                table.snapshots.contains_key(id),
                "{id} unavailable: {}",
                view.cards[0].title
            );
            assert!(
                view.cards
                    .iter()
                    .all(|c| c.actions.iter().all(|a| a.id != step))
            );
            assert!(view.cards.iter().all(|c| {
                c.values
                    .iter()
                    .all(|v| !matches!(v.label.as_str(), "Body" | "Parts"))
            }));
            assert!(
                table
                    .invoke(VttActionRequest {
                        projection: id.into(),
                        card: view.cards[0].id.clone(),
                        action: step.into(),
                        payload: vec![],
                        epoch: view.epoch,
                        revision: view.revision
                    })
                    .is_err()
            );
        }
        assert_eq!(table.host.sequence(), before);
        assert_eq!(table.host.read(|s, _| s.sim.state().tick)?, tick);
        drop(table);
        table = FamilyTable::open(&path)?;
    }
    drop(table);
    std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    let lock = path.with_extension("cosm.lock");
    if lock.exists() {
        std::fs::remove_file(lock).map_err(|e| e.to_string())?;
    }
    Ok(())
}
