use super::*;
use cosmograph::asserted::{Assertion, Place, Route};

impl App {
    pub(crate) fn maybe_storylet_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.storylet_selftest || self.storylet_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_secs(2))
        {
            return;
        }
        self.storylet_fired = true;

        use isocosm_campaign::{
            StoryletEffect, StoryletProposal, StoryletRequirements, WorldFact,
        };
        let ready = StoryletProposal {
            key: "gate-greeting".to_owned(),
            entry: "A stranger greets you at the gate.".to_owned(),
            tags: Vec::new(),
            requirements: StoryletRequirements::default(),
            roles: Vec::new(),
            effects: vec![StoryletEffect::Fact {
                fact: WorldFact {
                    id: "gate-met".to_owned(),
                    kind: "event".to_owned(),
                    text: "The party met a stranger at the gate.".to_owned(),
                    tags: Vec::new(),
                },
            }],
        };
        let locked = StoryletProposal {
            key: "cult-rises".to_owned(),
            entry: "The eel cult stirs in the deep.".to_owned(),
            tags: Vec::new(),
            requirements: StoryletRequirements {
                faction_tags: vec!["cult".to_owned()],
                ..Default::default()
            },
            roles: Vec::new(),
            effects: Vec::new(),
        };
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                ui.world
                    .storylets
                    .insert("gate-greeting".to_owned(), ready.clone());
                ui.world
                    .storylets
                    .insert("cult-rises".to_owned(), locked.clone());
                ui.open_storylets();
            });
        }
        self.pump_storylets(ctx);
        {
            let runner = &*ctx.runner;
            for row in &runner.state().storylets {
                eprintln!(
                    "[isocosm] storylet selftest: {} available={} status={:?} entry={:?}",
                    row.key, row.available, row.status, row.entry
                );
            }
        }
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                let idx = ui
                    .storylets
                    .iter()
                    .position(|r| r.key == "gate-greeting")
                    .unwrap_or(0);
                ui.storylet_selected = idx;
                ui.play_storylet();
            });
        }
        self.pump_storylets(ctx);
        let committed = self.journal.iter().any(|f| f.id == "gate-met");
        let status = Some(&*ctx.runner)
            .map(|r| r.state().status.clone())
            .unwrap_or_default();
        eprintln!(
            "[isocosm] storylet selftest: played | journal has 'gate-met': {committed} | status: {status}"
        );
    }

    pub(crate) fn maybe_overmap_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.overmap_selftest || self.overmap_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_secs(2))
        {
            return;
        }
        self.overmap_fired = true;

        use isocosm_campaign::{ItemId, ItemInstance};
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                let place = |id: &str, name: &str| Place {
                    key: id.to_owned(),
                    name: name.to_owned(),
                    tags: Default::default(),
                    map: None,
                    position: None,
                };
                for (id, name) in [
                    ("village", "Village"),
                    ("forest", "Deepwood"),
                    ("ruins", "Old Ruins"),
                    ("keep", "Grey Keep"),
                    ("citadel", "Sky Citadel"),
                ] {
                    ui.world.assert(Assertion::Place(place(id, name))).unwrap();
                }
                let route = |id: &str, from: &str, to: &str, weight: u32| Route {
                    key: id.to_owned(),
                    from: from.to_owned(),
                    to: to.to_owned(),
                    tags: Default::default(),
                    weight,
                };
                ui.world
                    .assert(Assertion::Route(route("r1", "village", "forest", 2)))
                    .unwrap();
                ui.world
                    .assert(Assertion::Route(route("r2", "forest", "ruins", 3)))
                    .unwrap();
                ui.world
                    .assert(Assertion::Route(route("r3", "village", "keep", 5)))
                    .unwrap();
                ui.world
                    .assert(Assertion::Route(route("r4", "keep", "citadel", 4)))
                    .unwrap();

                let party = ui.viewer.clone().unwrap_or_else(|| "dm".to_owned());
                ui.world
                    .party_node
                    .insert(party.clone(), "village".to_owned());
                for node in ["village", "forest", "ruins"] {
                    ui.world.reveal(&party, node);
                }
                if let Some(token) = ui.map.tokens.iter_mut().find(|t| t.id == TokenId(1)) {
                    token.owner = Some(party.clone());
                }
                ui.inventories.entry(TokenId(1)).or_default().items.insert(
                    ItemId::new("citadel-chart"),
                    ItemInstance {
                        id: ItemId::new("citadel-chart"),
                        template: "map".to_owned(),
                        name: "Chart to the Sky Citadel".to_owned(),
                        quantity: 1,
                        tags: vec!["map".to_owned(), "reveals:citadel".to_owned()],
                        modifiers: Vec::new(),
                        appearance_layers: Vec::new(), material: None, make: None, condition: None,
                    },
                );
                ui.open_overmap();
                ui.request_map_read();
            });
        }
        self.pump_overmap_read(ctx);
        if self.overmap_source_time_selftest {
            let origin = Some(&*ctx.runner).map(|runner| self.snapshot_of(runner.state()));
            if let Some(origin) = origin {
                self.history = Journal::new();
                self.history_origin = Some(origin);
                self.source_history_len = None;
                self.source_history_attached = false;
                self.emit_host_event(
                    ctx,
                    GameEvent::Fact(WorldFact {
                        id: "overmap-source-time-receipt".to_owned(),
                        kind: "history".to_owned(),
                        text: "The survey was filed after the route was drawn.".to_owned(),
                        tags: vec!["receipt".to_owned()],
                    }),
                );
                {
                    let runner = &mut *ctx.runner;
                    runner.update(|ui| {
                        ui.overmap_source_slider.value = 0.0;
                        ui.sync_overmap_source_time();
                        ui.status = "source-time receipt: historical prefix selected".to_owned();
                    });
                }
                eprintln!(
                    "[isocosm] overmap source-time selftest: selected event 0 of 1; live authority retained"
                );
            }
        }
        eprintln!(
            "[isocosm] overmap selftest: seeded 5 places, party at the village knowing 3, \
             carrying a chart to the citadel; reading the map reveals keep + citadel"
        );
    }
}
