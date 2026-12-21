use super::*;

impl Simulation {
    pub(super) fn check_interval(
        &self,
        process: &Process,
        gates: Option<&Gates>,
        first: Id,
        due: u64,
        work: &Work,
    ) -> Result<()> {
        let remaining =
            (self.genesis.rules.limits.events_per_advance as u64).saturating_sub(work.evaluations);
        if due <= remaining {
            return Ok(());
        }
        let Some(body) = self.body_at_start(first) else {
            return Ok(());
        };
        if gates.is_some_and(|g| !g.open(body, &World::of(&self.state, &self.genesis.rules))) {
            return Ok(());
        }
        let decisions =
            process.causation == Causation::Choice && body.method == Method::Deliberative;
        let (minimum, kind) = if decisions {
            (
                due.saturating_sub(self.chosen.decisions_at(self.state.tick)),
                "decisions",
            )
        } else if process.takes_shared() {
            (due, "demands")
        } else {
            (due, "resolutions")
        };
        if minimum > remaining {
            return Err(format!(
                "advance exceeds configured operation budget at {} on tick {}: at least {minimum} {kind}, {remaining} evaluations left",
                process.id, self.state.tick
            ));
        }
        Ok(())
    }

    pub(super) fn charge(&self, work: &mut Work, id: &str, step: &str) -> Result<()> {
        if work.evaluations >= self.genesis.rules.limits.events_per_advance as u64 {
            return Err(format!(
                "advance exceeds configured operation budget at {id} ({step}) on tick {}",
                self.state.tick
            ));
        }
        work.evaluations += 1;
        if crate::profile::summing() {
            crate::profile::tally(step, 1);
        }
        Ok(())
    }

    pub(super) fn scheduled_choice(
        &mut self,
        actor: Id,
        process: &Process,
        work: &mut Work,
    ) -> Result<Deliberated> {
        if process.causation == Causation::Choice
            && self.chosen.pending(actor, self.state.tick)
            && self
                .body_at_start(actor)
                .is_some_and(|e| e.method == Method::Deliberative)
        {
            self.charge(work, &process.id, "decisions")?;
        }
        Ok(self.deliberate(actor, process))
    }
}

impl Process {
    pub(crate) fn uniform_exchange(&self) -> bool {
        if self.causation != Causation::Transition
            || self.target.is_some()
            || self.risk.is_some()
            || self.note
            || !self.goal_directives.is_empty()
            || self.port_feeding.is_some()
            || !self.commitments.is_empty()
        {
            return false;
        }
        let mut shared = false;
        for effect in &self.effects {
            match effect {
                Effect::Transfer {
                    from: Binding::Place,
                    to: Binding::Actor,
                    amount: Amount::Fixed(_),
                    ..
                }
                | Effect::Transfer {
                    from: Binding::Actor,
                    to: Binding::Place,
                    amount: Amount::Fixed(_),
                    ..
                } => shared = true,
                Effect::Transform {
                    who: Binding::Actor,
                    ..
                }
                | Effect::Condition { .. } => {},
                _ => return false,
            }
        }
        shared
            && self.requires.iter().all(|q| match q {
                Query::Alive(Binding::Actor)
                | Query::Trait {
                    who: Binding::Actor,
                    ..
                }
                | Query::Trades {
                    who: Binding::Actor,
                    ..
                }
                | Query::Account {
                    who: Binding::Actor | Binding::Place,
                    ..
                }
                | Query::Below {
                    who: Binding::Actor | Binding::Place,
                    ..
                }
                | Query::FixingCanopy
                | Query::FixingShare { .. }
                | Query::Age { .. }
                | Query::Expresses { .. } => true,
                Query::Computed(expr) => {
                    !expr.draws()
                        && expr
                            .reads()
                            .iter()
                            .all(|r| matches!(r.body(), Binding::Actor | Binding::Place))
                },
                _ => false,
            })
    }
}
