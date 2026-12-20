use eponym_play::endpoint::EponymEndpoint;
use cosmograph_host::fixtures::fixture;

fn main() -> Result<(), String> {
    let f = fixture();
    let mut endpoint = EponymEndpoint::open(&f.world, f.participants[0])?;
    graphshell_endpoint::stdio::serve_basic(&mut endpoint, std::io::stdin().lock(), std::io::stdout().lock())
        .map_err(|e| format!("{e:?}"))
}
