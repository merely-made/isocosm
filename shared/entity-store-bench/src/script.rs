use crate::pack::Plan;
use crate::play::Times;
use crate::table::Table;
use crate::Store;

#[cfg(not(feature = "script"))]
pub struct Scripts;

#[cfg(not(feature = "script"))]
impl Scripts {
    pub fn load(_: &Plan, _: bool) -> Result<Self, String> {
        Ok(Self)
    }

    #[must_use]
    pub const fn has(&self, _: usize) -> bool {
        false
    }

    pub fn run_each<S: Store>(&mut self, _: &mut Table<S>, _: usize, _: &mut Times) -> Result<u64, String> {
        Err("built without scripts".into())
    }
}

#[cfg(feature = "script")]
pub use scripted::Scripts;

#[cfg(feature = "script")]
mod scripted {
    use didgeridoo::{Closure, Executor, Function, Lua, StashedFunction, Table as LuaTable, Value};

    use std::time::Instant;

    use super::{Plan, Store, Table, Times};
    use crate::process::{hand_back, is_outcome};

    const BATCH_ROWS: usize = 4096;

    pub struct Scripts {
        lua: Lua,
        functions: Vec<Option<StashedFunction>>,
        rows: Vec<i64>,
    }

    impl Scripts {
        pub fn load(plan: &Plan, enabled: bool) -> Result<Self, String> {
            let mut lua = Lua::core();
            let mut functions = Vec::with_capacity(plan.steps.len());
            for step in &plan.steps {
                let Some(source) = step.script.as_deref().filter(|_| enabled) else {
                    functions.push(None);
                    continue;
                };
                let executor = lua
                    .try_enter(|ctx| {
                        let closure = Closure::load(ctx, Some(step.name.as_str()), source.as_bytes())?;
                        Ok(ctx.stash(Executor::start(ctx, closure.into(), ())))
                    })
                    .map_err(|error| format!("{}: {error}", step.name))?;
                lua.finish(&executor).map_err(|error| format!("{}: {error}", step.name))?;
                let function = lua
                    .try_enter(|ctx| {
                        let function = ctx.fetch(&executor).take_result::<Function>(ctx)??;
                        Ok(ctx.stash(function))
                    })
                    .map_err(|error| format!("{}: {error}", step.name))?;
                functions.push(Some(function));
            }
            Ok(Self { lua, functions, rows: Vec::new() })
        }

        #[must_use]
        pub fn has(&self, at: usize) -> bool {
            self.functions[at].is_some()
        }

        pub fn run_each<S: Store>(
            &mut self,
            table: &mut Table<S>,
            at: usize,
            times: &mut Times,
        ) -> Result<u64, String> {
            let write = table.plan.steps[at].write;
            let read = table.plan.steps[at].read.clone();
            let width = usize::from(table.plan.words[usize::from(write)]);
            let stride = width + read.iter().map(|kind| usize::from(table.plan.words[usize::from(*kind)])).sum::<usize>();
            let tick = table.tick.cast_signed();
            let mut rows = std::mem::take(&mut self.rows);
            rows.clear();
            let start = Instant::now();
            table.store.each(write, &read, |_, words, reads| {
                rows.extend_from_slice(words);
                for words in reads {
                    rows.extend_from_slice(words);
                }
            });
            let gathered = start.elapsed();
            times.gather += gathered;
            times.steps[at] += gathered;
            let function = self.functions[at].as_ref().ok_or("no script")?;
            let start = Instant::now();
            for batch in rows.chunks_mut(BATCH_ROWS * stride) {
                call(&mut self.lua, function, batch, stride, width, tick)
                    .map_err(|error| format!("{}: {error}", table.plan.steps[at].name))?;
            }
            times.vm += start.elapsed();
            let mut found = std::mem::take(&mut table.found);
            let mut row = 0;
            let start = Instant::now();
            table.store.each(write, &read, |key, words, _| {
                words.copy_from_slice(&rows[row * stride..row * stride + width]);
                row += 1;
                if is_outcome(words[0]) {
                    found.push((key, words[0]));
                }
            });
            let scattered = start.elapsed();
            times.scatter += scattered;
            times.steps[at] += scattered;
            hand_back(&mut table.outcomes, &mut table.outcome_count, at, &mut found);
            table.found = found;
            self.rows = rows;
            Ok(row as u64)
        }
    }

    fn call(
        lua: &mut Lua,
        function: &StashedFunction,
        batch: &mut [i64],
        stride: usize,
        width: usize,
        tick: i64,
    ) -> Result<(), String> {
        let count = (batch.len() / stride) as i64;
        let (executor, rows) = lua
            .try_enter(|ctx| {
                let rows = LuaTable::new(&ctx);
                for (at, word) in batch.iter().enumerate() {
                    rows.set_raw(&ctx, Value::Integer(at as i64 + 1), Value::Integer(*word))?;
                }
                let arguments = (rows, count, stride as i64, width as i64, tick);
                let executor = Executor::start(ctx, ctx.fetch(function), arguments);
                Ok((ctx.stash(executor), ctx.stash(rows)))
            })
            .map_err(|error| error.to_string())?;
        lua.execute::<()>(&executor).map_err(|error| error.to_string())?;
        lua.try_enter(|ctx| {
            let rows = ctx.fetch(&rows);
            for row in 0..batch.len() / stride {
                for word in 0..width {
                    let at = row * stride + word;
                    batch[at] = rows.get::<_, i64>(ctx, at as i64 + 1)?;
                }
            }
            Ok(())
        })
        .map_err(|error| error.to_string())
    }
}
