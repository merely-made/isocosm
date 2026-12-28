use super::*;
use crate::continuation::LoopPhase;
use cosmograph::flows::{Flow, MadeBy};
use cosmograph::rules::{Binding, Effect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Question,
    Input,
    Threat,
    Fight,
    Meal,
    Birth,
    Request,
    Wound,
    Hunger,
}

impl Need {
    pub fn sentence(self) -> &'static str {
        match self {
            Self::Question => "A decision is waiting.",
            Self::Input => "You just gave input.",
            Self::Threat => "Your creature senses danger.",
            Self::Fight => "Your creature is in a fight.",
            Self::Meal => "Your creature is eating.",
            Self::Birth => "A birth is happening.",
            Self::Request => "Your creature is acting on your request.",
            Self::Wound => "Your creature is wounded.",
            Self::Hunger => "Your creature needs food.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Passing {
    pub enabled: bool,
    pub max_ticks: u64,
    pub stretch_ms: u64,
    pub hold_ms: u64,
    pub stop: Stops,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stops {
    pub threat: bool,
    pub fight: bool,
    pub meal: bool,
    pub birth: bool,
    pub request: bool,
    pub wound: bool,
    pub hunger: bool,
}

impl Default for Passing {
    fn default() -> Self {
        Self {
            enabled: true,
            max_ticks: 1440,
            stretch_ms: 1000,
            hold_ms: 2000,
            stop: Stops::default(),
        }
    }
}

impl Default for Stops {
    fn default() -> Self {
        Self {
            threat: true,
            fight: true,
            meal: true,
            birth: true,
            request: true,
            wound: true,
            hunger: true,
        }
    }
}

#[derive(Default)]
pub(super) struct Passage {
    pub settings: Option<Passing>,
    pub held: bool,
    pub recent_us: u64,
    pub stopped: Option<(Tick, Need)>,
}

fn meal(effect: &Effect) -> bool {
    matches!(effect, Effect::Eat { .. }) || effect.branches().any(meal)
}

fn attack(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Wound {
            who: Binding::Target,
            ..
        } | Effect::Eat {
            from: Binding::Target,
            ..
        }
    ) || effect.branches().any(attack)
}

impl Stops {
    pub(super) fn read(
        self,
        session: &Session,
        game: &crate::spatial::Game,
        flows: &[Flow],
    ) -> Option<Need> {
        let saved = game.continuation.as_ref()?;
        if saved.review.is_some()
            || saved.checkpoint.is_some()
            || saved.world_end.is_some()
            || !matches!(saved.phase, LoopPhase::Running | LoopPhase::Watching)
        {
            return Some(Need::Question);
        }
        if saved.phase == LoopPhase::Watching {
            return None;
        }
        let sim = &session.sim;
        let focus = sim.plays(saved.participant)?;
        let lineage = &sim.state().population.get(focus)?.lineage;
        let mut members = sim.deployment(saved.participant);
        members.insert(focus);
        for target in super::frame::pins(sim, saved.participant) {
            if let cosmograph::attention::Target::Entity(id) = target {
                members.insert(id);
            }
        }
        members.into_iter().find_map(|actor| {
            let e = sim.state().population.get(actor)?;
            if !e.alive || e.lineage != *lineage { return None; }
            self.for_member(session, saved, flows, actor)
        })
    }

    fn for_member(self, session: &Session, saved: &crate::continuation::Continuation,
        flows: &[Flow], actor: Id) -> Option<Need> {
        let sim = &session.sim;
        let state = sim.state();
        let body = state.population.get(actor)?;
        if self.birth && ((body.born == state.tick && state.tick != 0) || saved.happenings.iter().any(|h|
            matches!(h, Happening::Born { parent, child } if *parent == actor || *child == actor))) {
            return Some(Need::Birth);
        }
        let rules = &sim.genesis().rules;
        if self.fight || self.meal {
            for flow in flows {
                let MadeBy::Process(id) = &flow.made_by else {
                    continue;
                };
                let Some(p) = rules.processes.get(id) else {
                    continue;
                };
                let from = flow.from.0.body();
                let to = flow.to.0.body();
                if self.fight
                    && from == Some(actor)
                    && to != Some(actor)
                    && p.effects.iter().chain(&p.commitments).any(attack)
                {
                    return Some(Need::Fight);
                }
                if self.meal
                    && to == Some(actor)
                    && from != Some(actor)
                    && p.effects.iter().chain(&p.commitments).any(meal)
                {
                    return Some(Need::Meal);
                }
            }
            if self.fight
                && state.events.values().any(|event| {
                    event.tick == state.tick
                        && (event.subject == actor || event.object == Some(actor))
                        && rules
                            .processes
                            .get(&event.process)
                            .is_some_and(|p| p.effects.iter().chain(&p.commitments).any(attack))
                })
            {
                return Some(Need::Fight);
            }
        }
        if self.wound && body.parts.values().any(|p| !p.losses.is_empty()) {
            return Some(Need::Wound);
        }
        if self.request && sim.following_request(saved.participant, actor) {
            return Some(Need::Request);
        }
        if self.hunger && sim.seeks_food(actor) {
            return Some(Need::Hunger);
        }
        if self.threat && targeted(session, actor) {
            return Some(Need::Threat);
        }
        None
    }
}

impl Mesocosm {
    pub(super) fn need(&self, world: &World) -> Option<Need> {
        if self.held() || self.review.is_some() {
            return Some(Need::Question);
        }
        if self.passage.recent_us > 0 {
            return Some(Need::Input);
        }
        let session = session(world);
        if let Some((tick, need)) = self.passage.stopped
            && tick == session.sim.state().tick
        {
            return Some(need);
        }
        self.passage
            .settings
            .map(|s| s.stop)
            .unwrap_or_default()
            .read(&session, &self.spatial, &[])
    }
}

impl Runtime {
    pub fn needs_you(&self) -> Option<Need> {
        self.product().need(self.world())
    }

    pub fn passing_settings(&self) -> Option<Passing> {
        self.product().passage.settings
    }

    pub fn configure_passing(&mut self, setting: Passing) {
        let product = self.driver.product_mut();
        product.passage.settings = Some(setting);
        product.passage.stopped = None;
        product.interrupt_span();
        product.background = true;
        self.driver.set_max_steps(1);
    }

    pub fn hold_play_speed(&mut self, held: bool) {
        let product = self.driver.product_mut();
        product.passage.held = held;
        if held {
            product.interrupt_span();
        }
    }

    pub fn play_speed_held(&self) -> bool {
        self.product().passage.held
    }

    pub fn passing(&self) -> bool {
        self.product().pending.as_ref().is_some_and(|p| p.passing())
    }

    pub fn input_now(&mut self) {
        let product = self.driver.product_mut();
        if let Some(settings) = product.passage.settings {
            product.passage.recent_us = settings.hold_ms.saturating_mul(1000);
            product.interrupt_span();
        }
    }
}

fn pursuing(actor: Id, other: Id, target: Option<Id>, detected: impl Fn(Id) -> bool) -> bool {
    target == Some(actor) && other != actor && detected(other)
}

pub(super) fn targeted(session: &Session, actor: Id) -> bool {
    let sim = &session.sim;
    let state = sim.state();
    let detected = |other| sim.detects_body(actor, other);
    if state.spatial_poses.iter().any(|(&other, pose)| {
        pose.travel.as_ref().is_some_and(|t| {
            t.arrives > state.tick && pursuing(actor, other, Some(t.target), detected)
        })
    }) {
        return true;
    }
    let Some(entry) = session.entries.iter().rev().find(|entry| {
        matches!(
            entry.command,
            cosmograph::Command::AdvanceBirthSpatial { .. }
                | cosmograph::Command::AdvanceSpatial { .. }
        )
    }) else {
        return false;
    };
    match &entry.command {
        cosmograph::Command::AdvanceBirthSpatial { steps, ticks, .. }
        | cosmograph::Command::AdvanceSpatial { steps, ticks, .. }
            if entry.tick + ticks == state.tick =>
        {
            steps.iter().any(|step| {
                let r = &step.request;
                sim.foraging_policy(&r.process).is_some()
                    && sim.spatial_steps().contains(&r.action)
                    && pursuing(actor, r.actor, r.target, detected)
            })
        },
        _ => false,
    }
}

#[test]
fn a_threat_requires_both_detection_and_current_pursuit() {
    let detected = |id| id == 2;
    assert!(!pursuing(1, 2, None, detected));
    assert!(!pursuing(1, 2, Some(3), detected));
    assert!(!pursuing(1, 3, Some(1), detected));
    assert!(pursuing(1, 2, Some(1), detected));
}

#[test]
fn only_the_focused_line_and_its_mesocosm_pins_can_interrupt_passage() {
    use cosmograph::attention::{Target, WindowAttention};
    let runtime = Runtime::bench(Founded::generated(9, 256).unwrap(), 1).unwrap();
    let mut game = runtime.save_game().spatial;
    let mut session = runtime.session().clone();
    let actor = runtime.critter().unwrap();
    let owner = game.continuation.as_ref().unwrap().participant;
    let groups = &session.sim.state().population.groups;
    let line = &session.sim.state().population.get(actor).unwrap().lineage;
    let member = |same| groups.iter().find_map(|(&first, group)| {
        let e = &group.entity;
        let id = first + u64::from(first == actor);
        (id < first + group.count && e.alive && (&e.lineage == line) == same
            && !cosmograph::directing::is_participant(e)).then_some(id)
    }).unwrap();
    let (scout, other) = (member(true), member(false));
    let stop = Stops { birth: true, threat: false, fight: false, meal: false, wound: false, hunger: false, request: false };
    let birth = |game: &mut crate::spatial::Game, parent| {
        game.continuation.as_mut().unwrap().happenings = vec![Happening::Born { parent, child: u64::MAX }];
    };
    birth(&mut game, scout);
    assert_eq!(stop.read(&session, &game, &[]), None);
    let attention = WindowAttention { examined: None,
        pinned: [actor, scout, other].map(Target::Entity).into() };
    session.attach_window(owner, "vtt".into(), attention.clone()).unwrap();
    assert_eq!(stop.read(&session, &game, &[]), None);
    session.attach_window(owner, "mesocosm".into(), attention).unwrap();
    assert_eq!(stop.read(&session, &game, &[]), Some(Need::Birth));
    birth(&mut game, other);
    assert_eq!(stop.read(&session, &game, &[]), None);
    birth(&mut game, actor);
    assert_eq!(stop.read(&session, &game, &[]), Some(Need::Birth));
}

#[test]
fn the_first_tick_with_a_meal_a_fight_or_a_birth_ends_the_span() {
    use cosmograph::flows::Holder;
    let runtime = Runtime::bench(Founded::generated(9, 256).unwrap(), 1).unwrap();
    let actor = runtime.critter().unwrap();
    for need in [Need::Meal, Need::Fight, Need::Birth] {
        let mut game = runtime.save_game().spatial;
        let mut session = runtime.world().session().unwrap().clone();
        let start = session.sim.state().tick;
        let feed = session
            .sim
            .genesis()
            .rules
            .processes
            .values()
            .find(|p| p.effects.iter().any(meal) && p.effects.iter().any(attack))
            .unwrap()
            .id
            .clone();
        let stops = Stops {
            meal: true,
            fight: true,
            birth: true,
            request: false,
            hunger: false,
            wound: false,
            threat: false,
        };
        let mut seen = None;
        crate::continuation::round::advance_span(
            &mut session,
            &mut game,
            &mut Default::default(),
            None,
            |s, current, _| {
                let tick = s.sim.state().tick;
                let mut frame = current.clone();
                let mut announced = Vec::new();
                if tick == start + 2 {
                    if need == Need::Birth {
                        frame
                            .continuation
                            .as_mut()
                            .unwrap()
                            .happenings
                            .push(Happening::Born {
                                parent: actor,
                                child: actor + 1,
                            });
                    } else {
                        let (from, to) = if need == Need::Meal {
                            (actor + 1, actor)
                        } else {
                            (actor, actor + 1)
                        };
                        announced.push(Flow {
                            tick,
                            made_by: MadeBy::Process(feed.clone()),
                            amount: 1,
                            count: 1,
                            from: (Holder::Entity(from), "tissue".into()),
                            to: (Holder::Entity(to), "tissue".into()),
                            from_kind: None,
                            to_kind: None,
                            body_locations: [None; 2],
                            composition: None,
                        });
                    }
                }
                seen = stops.read(s, &frame, &announced);
                seen.is_some() || tick >= start + 4
            },
        )
        .unwrap();
        assert_eq!(seen, Some(need));
        assert_eq!(session.sim.state().tick, start + 2);
    }
}
