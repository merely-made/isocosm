use cosmograph_host::{endpoint::SimEndpoint, fixtures::fixture};

fn main() -> Result<(), String> {
    let mut endpoint = SimEndpoint::new(fixture().world, None);
    graphshell_endpoint::stdio::serve_basic(&mut endpoint, std::io::stdin().lock(), std::io::stdout().lock())
        .map_err(|e| format!("{e:?}"))
}
