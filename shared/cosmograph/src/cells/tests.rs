// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H15 in the sim, over drawn worlds: the cells hold each
//! site's fluid account after every tick; a space dug below the water level
//! floods to it and stops, and its settled water wakes when a cell opens
//! beside it; fire burns to smoke and ash under the act that lit it, the
//! total held; water on lava makes glass with the masses balanced; and the
//! grain reaches the same state however an advance is cut and whoever
//! watches the site.

use super::*;
use crate::hunks::WorldEffect;
use crate::{rules::AccountKind, schema::fields::Conversion, simulation::matter};
use isometer_space::{Atlas, Edit, Op, Shape, store};

mod fire;
mod flood;

const FULL: u64 = 1_000;
const WATER: &str = "test:water";
const SMOKE: &str = "test:smoke";

/// A drawn world whose water flows, wood burns to ash and smoke, and water
/// on lava makes glass; every site dry, its water level `dry` under ground.
struct World {
    sim: Simulation,
    site: Id,
    actor: Id,
    top: i64,
    wood: u8,
    ash: u8,
    lava: u8,
    glass: u8,
    water: u8,
}

fn material(key: &str, density: u64, account: &str) -> Material {
    Material {
        key: key.into(),
        lineage: "world:ground".into(),
        density: Some(density),
        account: Some(account.into()),
        flow: None,
        burn: None,
    }
}

fn channel(key: &str, meaning: Meaning, class: Class) -> Channel {
    Channel {
        key: key.into(),
        meaning,
        grain: Grain::Cells,
        class,
    }
}

fn world(seed: u64) -> World {
    let founding = crate::Founding {
        seed,
        sites: 4,
        population: 12,
        map: Some(crate::map::Layout::Grid(crate::map::Grid {
            shape: "shape:plane".into(),
            width: 2,
            height: 2,
            side: 64,
            elevation: [16, 16],
            relief: [0, 0],
            sea_per_mille: 0,
        })),
        ..Default::default()
    };
    let mut g = founding.generate().unwrap();
    for k in [
        WATER,
        SMOKE,
        "test:wood",
        "test:ash",
        "test:lava",
        "test:glass",
    ] {
        g.rules.accounts.insert(
            k.into(),
            AccountKind::Matter {
                lineage: "world:ground".into(),
                reserve: false,
                provision: false,
            },
        );
    }
    g.rules.conditions.extend([HEAT.into(), BURNING.into()]);
    let m = &mut g.world.materials;
    let water = m.iter().position(|x| x.key == "world:water").unwrap();
    m[water] = Material {
        flow: Some(Flow { gas: false }),
        ..material("world:water", FULL, WATER)
    };
    m.push(Material {
        burn: Some(Burn {
            ignition: 60,
            rate: 20,
            heat: 90,
            ash: Some("test:ash".into()),
            smoke: Some("test:smoke".into()),
        }),
        ..material("test:wood", 300, "test:wood")
    });
    m.push(material("test:ash", 100, "test:ash"));
    m.push(Material {
        flow: Some(Flow { gas: true }),
        ..material("test:smoke", 50, SMOKE)
    });
    m.push(material("test:lava", 4_000, "test:lava"));
    m.push(material("test:glass", 5_000, "test:glass"));
    let id = |k: &str| m.iter().position(|x| x.key == k).unwrap() as u8;
    let (wood, ash, lava, glass) = (
        id("test:wood"),
        id("test:ash"),
        id("test:lava"),
        id("test:glass"),
    );
    g.world.conversions.push(Conversion {
        fluid: "world:water".into(),
        meets: "test:lava".into(),
        makes: "test:glass".into(),
    });
    g.world.fields.channels = vec![
        channel(
            "field:water",
            Meaning::Account {
                account: WATER.into(),
            },
            Class::Conserved,
        ),
        channel(
            "field:smoke",
            Meaning::Account {
                account: SMOKE.into(),
            },
            Class::Conserved,
        ),
        channel(
            "fire",
            Meaning::Condition {
                condition: HEAT.into(),
            },
            Class::Stored,
        ),
        channel(
            "field:burning",
            Meaning::Condition {
                condition: BURNING.into(),
            },
            Class::Stored,
        ),
    ];
    let mut sim = Simulation::new(g, crate::Execution::Individuals).unwrap();
    let actor = sim
        .state
        .population
        .groups
        .iter()
        .find(|(_, c)| {
            c.entity.alive
                && c.entity.kingdom != "kingdom:world"
                && c.entity.resident_site().is_some()
        })
        .map(|(id, _)| *id)
        .unwrap();
    let site = sim
        .state
        .population
        .get(actor)
        .unwrap()
        .resident_site()
        .unwrap();
    let top = store::Baseline::of(&sim.atlas().unwrap(), site)
        .unwrap()
        .top(20, 20);
    let key = sim.genesis.world.materials.len();
    assert!(key > 8);
    for s in sim.state.sites.values_mut() {
        s.conditions.insert("terrain:water".into(), top - 8);
    }
    World {
        sim,
        site,
        actor,
        top,
        wood,
        ash,
        lava,
        glass,
        water: water as u8,
    }
}

fn boxed(min: [i64; 3], max: [i64; 3]) -> Shape {
    Shape::Box { min, max }
}

impl World {
    fn dev(&mut self, op: Op, min: [i64; 3], max: [i64; 3]) {
        self.sim
            .edit(
                self.site,
                Edit {
                    op,
                    shape: boxed(min, max),
                },
            )
            .unwrap();
    }

    /// The water level, `dy` over the ground at the drawn spot.
    fn flood_level(&mut self, dy: i64) -> i64 {
        let level = self.top + dy;
        for s in self.sim.state.sites.values_mut() {
            s.conditions.insert("terrain:water".into(), level);
        }
        level
    }

    /// G1 and the conserved total, as they must stand after every tick.
    fn holds(&self) {
        assert_eq!(
            matter(&self.sim.state, &self.sim.genesis.rules),
            self.sim.conserved
        );
        for (site, s) in &self.sim.state.sites {
            let cells = self
                .sim
                .state
                .cells
                .sites
                .get(site)
                .map(SiteCells::totals)
                .unwrap_or_default();
            for (fluid, account) in [(self.water, WATER), (self.smoke(), SMOKE)] {
                assert_eq!(
                    s.accounts.get(account).copied().unwrap_or(0),
                    cells.get(&fluid).copied().unwrap_or(0),
                    "site {site}'s {account}"
                );
            }
        }
    }

    fn smoke(&self) -> u8 {
        rules_id(&self.sim.genesis, "test:smoke").unwrap()
    }

    /// A cell as the store holds it.
    fn stored(&self, cell: [i64; 3]) -> u8 {
        let view = self.sim.atlas().unwrap();
        let empty = store::empty(0);
        let s = self.sim.state.stores.get(&self.site).unwrap_or(&empty);
        store::material(s, &store::Baseline::of(&view, self.site).unwrap(), cell)
    }

    fn amount(&self, cell: [i64; 3]) -> u32 {
        self.sim
            .state
            .cells
            .sites
            .get(&self.site)
            .and_then(|s| s.fluid_at(cell))
            .map_or(0, |(_, a)| a)
    }

    /// Whether every brick sleeps and no heat emitter stands.
    fn idle(&self) -> bool {
        let p = Physics::of(&self.sim.genesis).unwrap().unwrap();
        !self.sim.cells_due(&p)
    }

    /// Advances a tick at a time while the grain works, up to `n`, holding
    /// G1 and the total after each; returns the ticks it took.
    fn run(&mut self, n: u64) -> u64 {
        for k in 0..n {
            self.sim.advance(1).unwrap();
            self.holds();
            if self.idle() {
                return k + 1;
            }
        }
        n
    }

    fn air(&self) -> u8 {
        self.sim.atlas().unwrap().materials().unwrap().air
    }
}

fn draw(seed: u64, domain: &str, n: u64) -> u64 {
    crate::draw(seed, domain, &[]) % n
}

#[test]
fn a_world_that_declares_no_flow_or_burn_holds_no_cell_and_hashes_as_before() {
    let w = world(1);
    let mut g = w.sim.genesis().clone();
    for m in &mut g.world.materials {
        (m.flow, m.burn) = (None, None);
    }
    g.world.conversions.clear();
    g.world.fields = FieldSchema::default();
    let mut a = World {
        sim: Simulation::new(g, crate::Execution::Individuals).unwrap(),
        ..w
    };
    assert!(Physics::of(&a.sim.genesis).unwrap().is_none());
    let pour = WorldEffect::Pour {
        material: "world:water".into(),
        at: [20, a.top + 1, 20],
        units: FULL,
    };
    assert!(a.sim.world_effect(a.site, &pour, EditBy::Dev).is_err());
    a.sim.advance(5).unwrap();
    assert!(a.sim.state.cells.is_empty());
    let json = serde_json::to_string(&a.sim.state).unwrap();
    assert!(!json.contains("\"cells\""));
}

#[test]
fn a_world_refuses_physics_it_cannot_run() {
    let g = world(2).sim.genesis().clone();
    let refused = |edit: &dyn Fn(&mut crate::simulation::Genesis)| {
        let mut g = g.clone();
        edit(&mut g);
        Simulation::new(g, crate::Execution::Individuals).is_err()
    };
    let at = |g: &crate::simulation::Genesis, k: &str| {
        g.world.materials.iter().position(|m| m.key == k).unwrap()
    };
    // A flowing account shared with a solid.
    assert!(refused(&|g| {
        let i = at(g, "test:ash");
        g.world.materials[i].account = Some(WATER.into());
    }));
    // A conversion whose masses do not balance.
    assert!(refused(&|g| {
        let i = at(g, "test:glass");
        g.world.materials[i].density = Some(4_999);
    }));
    // Wood with no smoke for what it spends past its ash.
    assert!(refused(&|g| {
        let i = at(g, "test:wood");
        g.world.materials[i].burn.as_mut().unwrap().smoke = None;
    }));
    // A Stored channel naming a condition the rules do not declare.
    assert!(refused(&|g| {
        g.rules.conditions.remove(HEAT);
    }));
    // A channel at a grain not built.
    assert!(refused(
        &|g| g.world.fields.channels[0].grain = Grain::Columns
    ));
    // Conserved meaning a condition.
    assert!(refused(
        &|g| g.world.fields.channels[2].class = Class::Conserved
    ));
    assert!(!refused(&|_| {}));
}

#[test]
fn water_on_lava_makes_glass_and_the_masses_balance() {
    for seed in 30..33 {
        let mut w = world(seed);
        let x = 8 + draw(seed, "x", 40) as i64;
        let z = 8 + draw(seed, "z", 40) as i64;
        let floor = w.top - 1;
        w.dev(Op::Carve, [x, floor, z], [x + 1, w.top + 1, z + 1]);
        w.dev(Op::Fill(w.lava), [x, floor, z], [x + 1, floor + 1, z + 1]);
        let total = w.sim.conserved;
        let pour = WorldEffect::Pour {
            material: "world:water".into(),
            at: [x, w.top, z],
            units: FULL,
        };
        w.sim.world_effect(w.site, &pour, EditBy::Dev).unwrap();
        assert_eq!(
            w.sim.conserved,
            total + u128::from(FULL),
            "seed {seed}: a dev pour comes from outside"
        );
        w.holds();
        w.run(40);
        assert_eq!(w.stored([x, floor, z]), w.glass, "seed {seed}");
        assert_eq!(w.amount([x, w.top, z]), 0);
        assert_eq!(
            w.sim.conserved, total,
            "seed {seed}: the water left with the glass"
        );
        // Control: water poured on rock beside it stays water.
        let pour = WorldEffect::Pour {
            material: "world:water".into(),
            at: [x + 1, w.top + 1, z],
            units: 10,
        };
        w.sim.world_effect(w.site, &pour, EditBy::Dev).unwrap();
        w.holds();
        assert!(w.sim.state.cells.sites[&w.site].totals()[&w.water] == 10);
    }
}
