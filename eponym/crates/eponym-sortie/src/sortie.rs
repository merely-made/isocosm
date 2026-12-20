use std::collections::BTreeMap;

use eponym_play::identity::{BodyRevisionId, Control, ControlIntent, SubjectId, Tick};
use cosmograph::schema::Id as AgreementId;
use eponym_play::vocabulary::{SHARED, STOOD_BY};
use cosmograph::social::{DeedKind, EndReason, RulingKind, Work};
use isometer_core::ground::ROCK;
use isometer_core::snapshot::{encode, hash_bytes};
use serde::{Deserialize, Serialize};

use crate::march;
use crate::party::{Pact, Part};
use crate::society::Society;

pub const SAFE_FALL: i32 = 4;

pub const LEAD: i32 = 8;
pub const TRAIL: i32 = 6;
pub const TEND_REACH: i32 = 1;
pub const TEND_DROP: i32 = SAFE_FALL + 2;
pub const STUCK: u64 = 4;
pub const MAX_TICKS: u64 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wound {
    pub subject: SubjectId,
    pub at: Tick,
    pub fell: i32,
    pub revision: BodyRevisionId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Salvage {
    pub what: u8,
    pub from: [i32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortieEvent {
    Departed {
        at: Tick,
    },
    Fell {
        who: SubjectId,
        at: Tick,
        dropped: i32,
    },
    Wounded {
        who: SubjectId,
        at: Tick,
        revision: BodyRevisionId,
    },
    Downed {
        who: SubjectId,
        at: Tick,
    },
    PactInvoked {
        at: Tick,
        under: AgreementId,
    },
    TaggedIn {
        at: Tick,
        to: SubjectId,
    },
    Tended {
        at: Tick,
        by: SubjectId,
        whom: SubjectId,
    },
    TaggedOut {
        at: Tick,
    },
    Dug {
        at: Tick,
        removed: u32,
    },
    Took {
        at: Tick,
        what: u8,
    },
    SharedOut {
        at: Tick,
        with: SubjectId,
    },
    Returned {
        at: Tick,
    },
}

pub struct Sortie {
    pub society: Society,
    pub control: Control,
    positions: BTreeMap<SubjectId, [i32; 3]>,
    parts: Vec<(SubjectId, Part)>,
    pact: Option<Pact>,
    outing: Option<AgreementId>,
    tend: Work,
    home: [i32; 3],
    site: [i32; 3],
    way_home: Vec<[i32; 2]>,
    way_index: usize,
    downed: Option<SubjectId>,
    shoulders: BTreeMap<SubjectId, i8>,
    progress: (i32, u64),
    tick: u64,
    pub wounds: Vec<Wound>,
    pub carried: Option<Salvage>,
    pub hewn: u32,
    pub events: Vec<SortieEvent>,
    trail: Vec<Vec<[i32; 3]>>,
    done: bool,
}

impl Sortie {
    #[allow(clippy::too_many_arguments)]
    pub fn muster(
        society: Society,
        control: Control,
        everyone: &[SubjectId],
        parts: Vec<(SubjectId, Part)>,
        pact: Option<Pact>,
        outing: Option<AgreementId>,
        tend: Work,
        home: [i32; 3],
        site: [i32; 3],
        way_home: Vec<[i32; 2]>,
        at: Tick,
    ) -> Self {
        let positions = everyone.iter().map(|subject| (*subject, home)).collect();
        let mut sortie = Self {
            society,
            control,
            positions,
            parts,
            pact,
            outing,
            tend,
            home,
            site,
            way_home,
            way_index: 0,
            downed: None,
            shoulders: BTreeMap::new(),
            progress: (i32::MAX, 0),
            tick: at.0,
            wounds: Vec::new(),
            carried: None,
            hewn: 0,
            events: vec![SortieEvent::Departed { at }],
            trail: Vec::new(),
            done: false,
        };
        sortie.push_trail();
        sortie
    }

    pub fn tick(&self) -> Tick {
        Tick(self.tick)
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub fn at(&self, subject: SubjectId) -> [i32; 3] {
        self.positions[&subject]
    }

    pub fn trail(&self) -> &[Vec<[i32; 3]>] {
        &self.trail
    }

    fn goal(&self) -> [i32; 2] {
        if self.carried.is_none() {
            [self.site[0], self.site[2]]
        } else {
            self.way_home[self.way_index]
        }
    }

    fn in_tend_reach(&self, healer: SubjectId, fallen: SubjectId) -> bool {
        let (at, down) = (self.positions[&healer], self.positions[&fallen]);
        march::apart(at, down) <= TEND_REACH && (at[1] - down[1]).abs() <= TEND_DROP
    }

    fn push_trail(&mut self) {
        let row = self.positions.values().copied().collect();
        self.trail.push(row);
    }

    fn walk(&mut self, subject: SubjectId, goal: [i32; 2]) {
        let from = self.positions[&subject];
        let mut shoulder = self.shoulders.get(&subject).copied().unwrap_or(0);
        let to = march::toward(self.society.world().volume(), from, goal, &mut shoulder);
        self.shoulders.insert(subject, shoulder);
        if to == from {
            return;
        }
        self.positions.insert(subject, to);
        let dropped = from[1] - to[1];
        if dropped > SAFE_FALL {
            self.events.push(SortieEvent::Fell {
                who: subject,
                at: self.tick(),
                dropped,
            });
            self.wound(subject);
            if subject == self.control.home() && self.downed.is_none() {
                self.downed = Some(subject);
                self.events.push(SortieEvent::Downed {
                    who: subject,
                    at: self.tick(),
                });
            }
        }
    }

    fn wound(&mut self, subject: SubjectId) {
        let at = self.tick();
        self.society.wound(subject, 1, at).expect("a peer's body takes the wound");
        let revision = BodyRevisionId(self.society.body_revision(subject));
        let fell = self
            .events
            .iter()
            .rev()
            .find_map(|event| match event {
                SortieEvent::Fell { who, dropped, .. } if *who == subject => Some(*dropped),
                _ => None,
            })
            .unwrap_or(0);
        self.wounds.push(Wound {
            subject,
            at: self.tick(),
            fell,
            revision,
        });
        self.events.push(SortieEvent::Wounded {
            who: subject,
            at: self.tick(),
            revision,
        });
    }

    pub fn advance(&mut self) -> bool {
        if self.done || self.tick - self.events_first_tick() >= MAX_TICKS {
            return false;
        }
        self.tick += 1;

        if let (Some(down), Some(pact)) = (self.downed, self.pact)
            && !self.control.tagged_in()
            && down == self.control.played()
            && self
                .society
                .agreement(pact.under)
                .is_some_and(|agreement| agreement.standing())
        {
            self.events.push(SortieEvent::PactInvoked {
                at: self.tick(),
                under: pact.under,
            });
            self.control
                .apply(ControlIntent::TagIn {
                    to: pact.successor,
                    at: self.tick(),
                })
                .expect("the pact fires only when nobody is tagged in");
            self.events.push(SortieEvent::TaggedIn {
                at: self.tick(),
                to: pact.successor,
            });
        }

        let played = self.control.played();
        if Some(played) != self.downed {
            match (self.control.tagged_in(), self.downed) {
                (true, Some(down)) => {
                    let at = self.positions[&down];
                    if !self.in_tend_reach(played, down) {
                        self.walk(played, [at[0], at[2]]);
                    }
                },
                _ => {
                    let goal = self.goal();
                    let before = Self::distance_to(self.positions[&played], goal);
                    if before < self.progress.0 {
                        self.progress = (before, 0);
                    }
                    if self.progress.1 >= STUCK {
                        self.dig(played, goal);
                        self.progress.1 = 0;
                    } else {
                        self.walk(played, goal);
                        let after = Self::distance_to(self.positions[&played], goal);
                        if after < self.progress.0 {
                            self.progress = (after, 0);
                        } else {
                            self.progress.1 += 1;
                        }
                    }
                },
            }
        }

        if let (true, Some(down)) = (self.control.tagged_in(), self.downed) {
            let healer = self.control.played();
            if self.in_tend_reach(healer, down) {
                let under = self
                    .pact
                    .expect("tag-in happened, so the pact exists")
                    .under;
                let tended = self
                    .society
                    .exercise(under, &self.tend, self.tick())
                    .expect("the pact's agreement exists");
                if tended.kind == RulingKind::Performed {
                    self.society
                        .record(self.tick(), healer, Some(down), DeedKind::new(STOOD_BY))
                        .expect("the healer's deed is recorded");
                    self.events.push(SortieEvent::Tended {
                        at: self.tick(),
                        by: healer,
                        whom: down,
                    });
                    self.downed = None;
                    self.control
                        .apply(ControlIntent::TagOut { at: self.tick() })
                        .expect("tagged in, so tag-out holds");
                    self.events.push(SortieEvent::TaggedOut { at: self.tick() });
                }
            }
        }

        let anchor = self.positions[&self.control.home()];
        let goal = self.goal();
        let movers: Vec<(SubjectId, Part)> = self.parts.clone();
        for (subject, part) in movers {
            if subject == self.control.played() || Some(subject) == self.downed {
                continue;
            }
            match part {
                Part::Scout { .. } => {
                    let mine = Self::distance_to(self.positions[&subject], goal);
                    let theirs = Self::distance_to(anchor, goal);
                    if mine + LEAD > theirs && !march::arrived(self.positions[&subject], goal) {
                        self.walk(subject, goal);
                    }
                },
                Part::Healer { .. } => {
                    if let Some(down) = self.downed {
                        if !self.in_tend_reach(subject, down) {
                            let fallen = self.positions[&down];
                            self.walk(subject, [fallen[0], fallen[2]]);
                        }
                    } else if march::apart(self.positions[&subject], anchor) > TRAIL {
                        let a = anchor;
                        self.walk(subject, [a[0], a[2]]);
                    }
                },
            }
        }

        let leader = self.positions[&self.control.home()];
        if self.carried.is_none() && march::arrived(leader, [self.site[0], self.site[2]]) {
            debug_assert!(self.society.world().ground().solid([leader[0], leader[1] - 1, leader[2]]));
            let salvage = Salvage {
                what: ROCK,
                from: self.site,
            };
            self.carried = Some(salvage);
            self.events.push(SortieEvent::Took {
                at: self.tick(),
                what: salvage.what,
            });
            self.progress = (i32::MAX, 0);
        }

        while self.carried.is_some()
            && self.way_index + 1 < self.way_home.len()
            && march::arrived(
                self.positions[&self.control.home()],
                self.way_home[self.way_index],
            )
        {
            self.way_index += 1;
            self.progress = (i32::MAX, 0);
        }

        if self.carried.is_some()
            && !self.control.tagged_in()
            && self.downed.is_none()
            && self.way_index + 1 == self.way_home.len()
            && march::arrived(
                self.positions[&self.control.home()],
                [self.home[0], self.home[2]],
            )
        {
            let leader = self.control.home();
            let with: Vec<SubjectId> = self.parts.iter().map(|(who, _)| *who).collect();
            for companion in with {
                self.society
                    .record(self.tick(), leader, Some(companion), DeedKind::new(SHARED))
                    .expect("the share is recorded");
                self.events.push(SortieEvent::SharedOut {
                    at: self.tick(),
                    with: companion,
                });
            }
            if let Some(outing) = self.outing {
                self.society
                    .end(outing, leader, EndReason::WorkDone, self.tick())
                    .expect("the expedition agreement stands until now");
            }
            self.events.push(SortieEvent::Returned { at: self.tick() });
            self.done = true;
        }

        self.push_trail();
        true
    }

    fn distance_to(at: [i32; 3], goal: [i32; 2]) -> i32 {
        (at[0] - goal[0]).abs().max((at[2] - goal[1]).abs())
    }

    fn dig(&mut self, subject: SubjectId, goal: [i32; 2]) {
        let at = self.positions[&subject];
        let heading = [(goal[0] - at[0]).signum(), (goal[1] - at[2]).signum()];
        let centre = [at[0] + heading[0], at[1] + 2, at[2] + heading[1]];
        let removed = self.society.carve(subject, centre, 1, self.tick()).unwrap_or(0);
        if removed > 0 {
            self.hewn += removed;
            self.events.push(SortieEvent::Dug {
                at: self.tick(),
                removed,
            });
        }
    }

    fn events_first_tick(&self) -> u64 {
        match self.events.first() {
            Some(SortieEvent::Departed { at }) => at.0,
            _ => 0,
        }
    }

    pub fn run(&mut self) {
        while !self.done && self.advance() {}
    }

    pub fn hash(&self) -> u64 {
        let receipt = (
            &self.trail,
            self.control.log(),
            &self.wounds,
            &self.carried,
            self.hewn,
            &self.events,
            self.society.hash(),
        );
        hash_bytes(&encode(&receipt).expect("a sortie receipt always encodes"))
    }
}
