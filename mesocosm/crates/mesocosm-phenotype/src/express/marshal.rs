use didgeridoo::{Context, Table, Value};

use super::request::{Ambient, Definition, PartView, Request, TractView};
use super::{Expression, Policy, Proposal, Refused};

pub(super) fn request_table<'gc>(ctx: Context<'gc>, request: &Request) -> Table<'gc> {
    let table = Table::new(&ctx);
    put_str(ctx, table, "trigger", request.trigger.word());
    put_str(ctx, table, "ruleset", &request.ruleset.hex());
    set(table, ctx, "revision", i64::from(request.revision));
    set(table, ctx, "material_mg", clamp(request.material_mg));

    let definitions = Table::new(&ctx);
    for (index, def) in request.definitions.iter().enumerate() {
        set(
            definitions,
            ctx,
            index as i64 + 1,
            definition_table(ctx, def),
        );
    }
    set(table, ctx, "definitions", definitions);

    let parts = Table::new(&ctx);
    for (index, part) in request.parts.iter().enumerate() {
        set(parts, ctx, index as i64 + 1, part_table(ctx, part));
    }
    set(table, ctx, "parts", parts);

    let candidates = Table::new(&ctx);
    for (index, id) in request.candidates.iter().enumerate() {
        set(candidates, ctx, index as i64 + 1, string(ctx, id));
    }
    set(table, ctx, "candidates", candidates);

    let conditions = Table::new(&ctx);
    for Ambient { name, value } in &request.conditions {
        set(conditions, ctx, string(ctx, name), *value);
    }
    set(table, ctx, "conditions", conditions);

    table
}

pub(super) fn entropy_table<'gc>(ctx: Context<'gc>, draws: &[u64]) -> Table<'gc> {
    let table = Table::new(&ctx);
    for (index, draw) in draws.iter().enumerate() {
        set(table, ctx, index as i64 + 1, (draw >> 1) as i64);
    }
    table
}

fn definition_table<'gc>(ctx: Context<'gc>, def: &Definition) -> Table<'gc> {
    let table = Table::new(&ctx);
    put_str(ctx, table, "id", &def.id);
    put_str(ctx, table, "seeding", &def.seeding);
    let roles = Table::new(&ctx);
    for (index, word) in def.expressed_by.iter().enumerate() {
        set(roles, ctx, index as i64 + 1, string(ctx, word));
    }
    set(table, ctx, "expressed_by", roles);
    table
}

fn part_table<'gc>(ctx: Context<'gc>, part: &PartView) -> Table<'gc> {
    let table = Table::new(&ctx);
    set(table, ctx, "part", i64::from(part.part));
    put_str(ctx, table, "role", &part.role);
    set(table, ctx, "cells", i64::from(part.cells));
    set(table, ctx, "free", i64::from(part.free));
    set(table, ctx, "cell_mg", clamp(part.cell_mg));
    let tracts = Table::new(&ctx);
    for (index, TractView { process, cells }) in part.tracts.iter().enumerate() {
        let tract = Table::new(&ctx);
        put_str(ctx, tract, "process", process);
        set(tract, ctx, "cells", i64::from(*cells));
        set(tracts, ctx, index as i64 + 1, tract);
    }
    set(table, ctx, "tracts", tracts);
    table
}

pub(super) fn proposal_of<'gc>(
    ctx: Context<'gc>,
    value: Value<'gc>,
    policy: Policy,
) -> Result<Proposal, Refused> {
    let table = as_table(value, "proposal")?;
    depth_ok(table, 0, policy)?;

    let (key, tracts) = match table.get_value(ctx, "tracts") {
        Value::Nil => match table.get_value(ctx, "sites") {
            Value::Nil => return Ok(Proposal::default()),
            found => ("proposal.sites", as_table(found, "proposal.sites")?),
        },
        found => ("proposal.tracts", as_table(found, "proposal.tracts")?),
    };
    let entries = tracts.length();
    if entries > policy.max_entries as i64 {
        return Err(Refused::Collection {
            entries: entries.max(0) as usize,
            limit: policy.max_entries,
        });
    }

    let mut out = Vec::new();
    for index in 1..=entries {
        let tract = as_table(tracts.get_value(ctx, index), &format!("{key}[]"))?;
        out.push(Expression {
            part: u32::try_from(integer(ctx, tract, "part")?).map_err(|_| Refused::Malformed {
                why: "part is not a part address".to_owned(),
            })?,
            process: text(ctx, tract, "process")?,
            cells: u32::try_from(integer(ctx, tract, "cells")?).map_err(|_| {
                Refused::Malformed {
                    why: "cells is not a cell count".to_owned(),
                }
            })?,
        });
    }
    Ok(Proposal { tracts: out })
}

fn depth_ok(table: Table<'_>, depth: usize, policy: Policy) -> Result<(), Refused> {
    if depth > policy.max_depth {
        return Err(Refused::Depth {
            limit: policy.max_depth,
        });
    }
    let mut seen = 0usize;
    for (_, value) in table.iter() {
        seen += 1;
        if seen > policy.max_entries {
            return Err(Refused::Collection {
                entries: seen,
                limit: policy.max_entries,
            });
        }
        if let Value::Table(nested) = value {
            depth_ok(nested, depth + 1, policy)?;
        }
    }
    Ok(())
}

fn as_table<'gc>(value: Value<'gc>, what: &str) -> Result<Table<'gc>, Refused> {
    match value {
        Value::Table(table) => Ok(table),
        other => Err(Refused::Malformed {
            why: format!("{what} is a {}, not a table", other.type_name()),
        }),
    }
}

fn integer<'gc>(ctx: Context<'gc>, table: Table<'gc>, key: &'static str) -> Result<i64, Refused> {
    table
        .get_value(ctx, key)
        .to_integer()
        .ok_or_else(|| Refused::Malformed {
            why: format!("{key} is not an integer"),
        })
}

fn text<'gc>(ctx: Context<'gc>, table: Table<'gc>, key: &'static str) -> Result<String, Refused> {
    match table.get_value(ctx, key) {
        Value::String(found) => {
            String::from_utf8(found.as_bytes().to_vec()).map_err(|_| Refused::Malformed {
                why: format!("{key} is not UTF-8"),
            })
        },
        other => Err(Refused::Malformed {
            why: format!("{key} is a {}, not a string", other.type_name()),
        }),
    }
}

pub(super) fn string<'gc>(ctx: Context<'gc>, value: &str) -> didgeridoo::String<'gc> {
    didgeridoo::String::from_slice(&ctx, value.as_bytes())
}

fn put_str<'gc>(ctx: Context<'gc>, table: Table<'gc>, key: &'static str, value: &str) {
    set(table, ctx, key, string(ctx, value));
}

fn clamp(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn set<'gc, K: didgeridoo::IntoValue<'gc>, V: didgeridoo::IntoValue<'gc>>(
    table: Table<'gc>,
    ctx: Context<'gc>,
    key: K,
    value: V,
) {
    table
        .set(ctx, key, value)
        .expect("a request key is a string or a positive index, never nil or NaN");
}
