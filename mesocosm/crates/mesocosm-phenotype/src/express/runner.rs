use didgeridoo::{Closure, DriveError, DriveLimits, Executor, IntoValue, Lua, StashedExecutor, Value};

use super::marshal::{entropy_table, proposal_of, request_table, string};
use super::{Entropy, Policy, Proposal, Refused, Request};

pub const ENTRYPOINT: &str = "express";

pub struct Runner {
    lua: Lua,
    policy: Policy,
}

impl Runner {
    pub fn load(script: &str, policy: Policy) -> Result<Self, Refused> {
        if policy.fuel <= 0 {
            return Err(Refused::Fuel { limit: policy.fuel });
        }
        let mut lua = Lua::core();
        lua.enter(|ctx| {
            if let Value::Table(math) = ctx.globals().get_value(ctx, "math") {
                for name in ["random", "randomseed"] {
                    math.set(ctx, name, Value::Nil)
                        .expect("a static name is a valid table key");
                }
            }
        });
        let executor = lua
            .try_enter(|ctx| {
                let closure = Closure::load(ctx, Some(ENTRYPOINT), script.as_bytes())?;
                Ok(ctx.stash(Executor::start(ctx, closure.into(), ())))
            })
            .map_err(|why| Refused::Script {
                why: why.to_string(),
            })?;
        run(&mut lua, &executor, policy)?;
        lua.try_enter(|ctx| {
            ctx.fetch(&executor).take_result::<()>(ctx)??;
            Ok(())
        })
        .map_err(|why| Refused::Script {
            why: why.to_string(),
        })?;
        Ok(Self { lua, policy })
    }

    pub fn policy(&self) -> Policy {
        self.policy
    }

    pub fn propose(&mut self, request: &Request, entropy: &Entropy) -> Result<Proposal, Refused> {
        let policy = self.policy;
        let executor = self
            .lua
            .try_enter(|ctx| {
                let name = string(ctx, ENTRYPOINT);
                let Value::Function(function) = ctx.globals().get_value(ctx, name) else {
                    return Err("no entrypoint".into_value(ctx).into());
                };
                let arguments = (
                    request_table(ctx, request),
                    entropy_table(ctx, &entropy.draws),
                );
                Ok(ctx.stash(Executor::start(ctx, function, arguments)))
            })
            .map_err(|_| Refused::NoEntrypoint)?;

        run(&mut self.lua, &executor, policy)?;

        let proposal = self
            .lua
            .try_enter(|ctx| {
                let value = ctx.fetch(&executor).take_result::<Value>(ctx)??;
                Ok(proposal_of(ctx, value, policy))
            })
            .map_err(|why| Refused::Script {
                why: why.to_string(),
            })??;

        let bytes = serde_json::to_vec(&proposal)
            .map(|bytes| bytes.len())
            .unwrap_or(usize::MAX);
        if bytes > policy.max_output_bytes {
            return Err(Refused::Output {
                bytes,
                limit: policy.max_output_bytes,
            });
        }
        Ok(proposal)
    }
}

fn run(lua: &mut Lua, executor: &StashedExecutor, policy: Policy) -> Result<(), Refused> {
    let limits = DriveLimits {
        max_ops: Some(u64::try_from(policy.fuel).unwrap_or(0)),
        max_heap_bytes: policy.max_heap_bytes,
    };
    didgeridoo::drive(lua, executor, limits)
        .map(|_| ())
        .map_err(|e| match e {
            DriveError::OutOfFuel { .. } => Refused::Fuel { limit: policy.fuel },
            DriveError::OverHeap { max_heap_bytes } => Refused::Heap {
                limit: max_heap_bytes,
            },
            DriveError::Runtime(why) => Refused::Script { why },
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROW: &str = "local t = {} local i = 0 while true do i = i + 1 t[i] = {} end";

    fn refusal(script: &str, policy: Policy) -> Refused {
        match Runner::load(script, policy) {
            Err(refused) => refused,
            Ok(_) => panic!("script was not refused"),
        }
    }

    #[test]
    fn growing_table_is_refused_for_fuel_when_fuel_is_tiny() {
        let policy = Policy::default();
        assert_eq!(
            refusal(GROW, policy),
            Refused::Fuel { limit: policy.fuel }
        );
    }

    #[test]
    fn growing_table_is_refused_for_heap_with_large_fuel() {
        let policy = Policy {
            fuel: i32::MAX,
            ..Policy::default()
        };
        assert_eq!(
            refusal(GROW, policy),
            Refused::Heap {
                limit: policy.max_heap_bytes
            }
        );
        assert_eq!(policy.max_heap_bytes, 16 * 1024 * 1024);
    }

    #[test]
    fn heap_ceiling_is_settable() {
        let policy = Policy {
            fuel: i32::MAX,
            max_heap_bytes: 1024 * 1024,
            ..Policy::default()
        };
        assert_eq!(refusal(GROW, policy), Refused::Heap { limit: 1024 * 1024 });
    }
}
