use std::process::ExitCode;
use std::time::Duration;

use entity_store_bench::measure::{Report, Run, built, play};
use entity_store_bench::pack::{KindSets, Plan, generate};
use entity_store_bench::with_store;

fn usage() -> String {
    format!(
        "entity-store-bench pack <seed> <file> [grouped]\nentity-store-bench run <store> <individuals> <ticks> <pack file> [native] [checked] [warm=<ticks>] [track=<kind>] [budget=<seconds>] [heap=<gibibytes>]\nstores built: {}",
        built().join(", ")
    )
}

fn value<T: std::str::FromStr>(words: &[String], name: &str) -> Result<Option<T>, String> {
    words
        .iter()
        .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
        .map(|text| text.parse::<T>().map_err(|_| format!("{name} does not read {text}")))
        .transpose()
}

fn run(arguments: &[String]) -> Result<String, String> {
    match arguments {
        [command, seed, file, rest @ ..] if command == "pack" => {
            let seed = seed.parse::<u64>().map_err(|error| error.to_string())?;
            let kind_sets = if rest.iter().any(|word| word == "grouped") { KindSets::Group } else { KindSets::Individual };
            let text = toml::to_string(&generate(seed, kind_sets)).map_err(|error| error.to_string())?;
            Plan::parse(&text)?;
            std::fs::write(file, &text).map_err(|error| error.to_string())?;
            Ok(format!("wrote {file}"))
        }
        [command, store, individuals, ticks, file, rest @ ..] if command == "run" => {
            let text = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
            let mut plan = Plan::parse(&text)?;
            if let Some(kind) = value::<String>(rest, "track")? {
                plan = plan.tracking(&kind)?;
            }
            let run = Run {
                individuals: individuals.parse().map_err(|_| "individuals is a count")?,
                ticks: ticks.parse().map_err(|_| "ticks is a count")?,
                warm: value(rest, "warm")?.unwrap_or(0),
                scripted: !rest.iter().any(|word| word == "native"),
                checked: rest.iter().any(|word| word == "checked"),
                budget: value::<u64>(rest, "budget")?.map(Duration::from_secs),
                heap_limit: value::<u64>(rest, "heap")?.map(|gibibytes| gibibytes << 30),
            };
            let report: Report = with_store!(store.as_str(), play, &plan, &run).ok_or_else(usage)??;
            toml::to_string(&report).map_err(|error| error.to_string())
        }
        _ => Err(usage()),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(text) => {
            eprintln!("{text}");
            ExitCode::FAILURE
        }
    }
}
