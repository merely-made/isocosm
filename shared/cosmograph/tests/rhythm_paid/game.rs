use super::*;
use cosmograph::{
    Execution, Founding, Session, Simulation,
    map::{Grid, Layout, Sea},
    rules::{self, Amount, Binding, Causation, Effect, Process, Query, Target},
    schema::{Id, Method, Part},
    spatial::{Stand, Templates, embodiment::Grounding},
};
use isometer_core::{BodyDocument, VolumeRef, Yaw};
use std::collections::BTreeMap;

fn process(id: &str, causation: Causation, effects: Vec<Effect>) -> Process {
    Process {
        id: id.into(),
        causation,
        requires: vec![Query::Alive(Binding::Actor)],
        commitments: vec![],
        effects,
        risk: None,
        target: None,
        period: None,
        priority: 0,
        need_account: None,
        need_below: 0,
        glyphs: Default::default(),
        invariants: ["sim:matter".into(), "sim:nonnegative".into()].into(),
        note: false,
        port_feeding: None,
        goal_directives: Vec::new(),
        turn: None,
    }
}

pub(super) const STEP: &str = "function:contract";
pub(super) const STING: &str = "function:secrete";
const FOOD: &str = "world:soil";

pub(super) struct Game {
    pub(super) session: Session,
    pub(super) score: Score,
    pub(super) seats: [Id; 2],
    pub(super) actors: [Id; 2],
}

pub(super) fn game(distance: i64, reserve: u64) -> Game {
    game_at(distance, reserve, false)
}

const AQUATIC: [&str; 3] = ["exchange:water", "support:buoyancy", "tolerance:immersion"];

pub(super) fn game_at(distance: i64, reserve: u64, submerged: bool) -> Game {
    ordered_game(distance, reserve, submerged, false)
}

pub(super) fn ordered_game(distance: i64, reserve: u64, submerged: bool, reverse: bool) -> Game {
    recorded_game(distance, reserve, submerged, reverse, false)
}

pub(super) fn recorded_game(distance: i64, reserve:u64, submerged:bool, reverse:bool, record:bool) -> Game {
    let mut g = Founding {
        sites: 4,
        population: 2,
        cohort_size: 1,
        lineages: 1,
        map: Some(Layout::Grid(Grid {
            width: 2,
            height: 2,
            shape: "shape:plane".into(),
            side: 64,
            elevation: [0; 2],
            relief: [0; 2],
            sea: Sea::Height {
                sea_height: if submerged { 12 } else { 0 },
            },
        })),
        ..Default::default()
    }
    .generate()
    .unwrap();
    let actors = [g.population.next_id - 2, g.population.next_id - 1];
    g.rules.functions = rules::default_functions();
    g.rules.shapes = rules::default_shapes();
    if submerged {
        g.rules.traits.extend(AQUATIC.map(str::to_owned));
    }
    let cost = |name, amount| {
        process(
            name,
            Causation::Choice,
            vec![Effect::Transfer {
                from: Binding::Actor,
                to: Binding::Place,
                account: FOOD.into(),
                amount: Amount::Fixed(amount),
            }],
        )
    };
    let mut contact = process(
        "test:sting",
        Causation::Choice,
        vec![Effect::Transfer {
            from: Binding::Target,
            to: Binding::Actor,
            account: FOOD.into(),
            amount: Amount::Fixed(1),
        }],
    );
    contact.target = Some(Target {
        same_place: true,
        alive: Some(true),
        lineage: None,
        among: Default::default(),
        weighted: false,
    });
    for p in [cost("test:upkeep", 1), cost("test:effort", 2), contact] {
        g.rules.processes.insert(p.id.clone(), p);
    }
    let window = cosmograph::operations::Window {
        min: [16; 2],
        max: [48; 2],
        depth: 8,
    };
    let guide = Simulation::new(g.clone(), Execution::Grouped).unwrap();
    let terrain = guide.site_geometry(0, &window, Default::default()).unwrap();
    let mut stands = Vec::new();
    for (actor, x) in actors.into_iter().zip([28, 28 + distance]) {
        let e = g.population.lift(actor).unwrap();
        e.place = 0;
        e.method = Method::Deliberative;
        let doc = BodyDocument::new(VolumeRef::from_tag(1), [1, 1, 2]);
        e.body = Some(doc.clone());
        if submerged {
            e.traits.extend(AQUATIC.map(str::to_owned));
        }
        let pose = Grounding::new(&terrain.volume)
            .find_member(e, [x, 5, 32], Yaw::Zero, [0; 3], &[], None)
            .unwrap();
        let patch = terrain.places.place_at(pose.at).unwrap();
        e.accounts = BTreeMap::from([(FOOD.into(), reserve)]);
        e.parts = [(
            doc.root,
            Part {
                functions: [STEP.into(), STING.into()].into(),
                cells: [(STEP.into(), 1), (STING.into(), 1)].into(),
                ..Default::default()
            }
            .into(),
        )]
        .into();
        e.patch = Some(patch);
        stands.push(Stand {
            actor: Some(actor),
            at: pose.at,
            yaw: pose.yaw,
            feet: pose.feet,
        });
    }
    g.rules.spatial_templates = Some(Templates {
        version: 3,
        window,
        places: Default::default(),
        eye: [0; 3],
        stands: [(0, stands)].into(),
        crossings: Vec::new(),
        foraging: BTreeMap::new(),
        body_spacing: 0,
        walking: None,
    });
    if record {
        g.rules.directing.get_or_insert_with(Default::default).movement = Some(Default::default());
    }
    let mut session = Session::new(g, Execution::Grouped).unwrap();
    let mut order = actors;
    if reverse {
        order.reverse();
    }
    let mut seats = order.map(|critter| {
        let participant = session
            .command(Command::Join)
            .unwrap()
            .strip_prefix("participant:")
            .unwrap()
            .parse()
            .unwrap();
        session
            .command(Command::Take {
                participant,
                critter,
            })
            .unwrap();
        participant
    });
    if reverse {
        seats.reverse();
    }
    let line = |actor| {
        let mut phrase = Phrase::new(Meter {
            pulses_per_measure: 12,
            measures: 2,
        })
        .unwrap();
        for (f, subdivisions) in [(STEP, 4), (STING, 3)] {
            phrase
                .record(
                    &session.sim,
                    actor,
                    0,
                    Toggle {
                        function: f.into(),
                        rhythm: Rhythm {
                            cycle: 1,
                            subdivisions,
                        },
                        on: true,
                        when: vec![],
                    },
                )
                .unwrap();
        }
        Line { actor, phrase }
    };
    let voice = |play| Voice {
        upkeep: "test:upkeep".into(),
        effort: "test:effort".into(),
        play,
    };
    let score = Score {
        origin_us: 10_000,
        tempo: Tempo {
            measure_us: 1_200_000,
            tolerance_us: 2000,
            samples_per_second: 48_000,
        },
        voices: [
            (STEP.into(), voice(Play::Move { cells: 1 })),
            (
                STING.into(),
                voice(Play::Contact {
                    process: "test:sting".into(),
                    reach: 1,
                    counters: Default::default(),
                }),
            ),
        ]
        .into(),
        seats: seats.into_iter().zip(actors.map(line)).collect(),
    };
    Game {
        session,
        score,
        seats,
        actors,
    }
}

impl Game {
    pub(super) fn open(&mut self) {
        self.session
            .perform(Action::Open(self.score.clone()))
            .unwrap();
    }
    pub(super) fn tap(&self, number: u64, actions: [Option<i8>; 2]) -> Action {
        let input = |i: usize| Input {
            input_us: actions[i].map(|_| 10_000 + 100_000 * number),
            latency_us: 0,
            toggles: Default::default(),
            direction: actions[i].map(|x| [x, 0, 0]),
            targets: [(STING.into(), self.actors[1 - i])].into(),
        };
        Action::Pulse(Pulse {
            number,
            inputs: [(self.seats[1], input(1)), (self.seats[0], input(0))].into(),
        })
    }
    pub(super) fn reserve(&self) -> [u64; 2] {
        self.actors.map(|id| {
            self.session
                .sim
                .state()
                .population
                .get(id)
                .unwrap()
                .accounts[FOOD]
        })
    }
}
