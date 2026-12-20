#[path = "session/model.rs"]
mod model;

fn main() {
    std::process::exit(model::run());
}
