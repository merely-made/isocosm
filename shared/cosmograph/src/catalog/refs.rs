use crate::process::Registry;
use crate::rules::{EffectKind, default_functions, default_shapes};

pub const KINGDOMS: [&str; 4] =
    ["kingdom:flora", "kingdom:fauna", "kingdom:myco", "kingdom:micro"];

pub const MAIN_KINGDOMS: [&str; 3] = ["kingdom:flora", "kingdom:fauna", "kingdom:myco"];

pub const FLOWS: &[&str] = &[
    "light",
    "water",
    "soil:nutrient",
    "soil:scarce",
    "sugar",
    "nectar",
    "pollen",
    "seed",
    "spore",
    "toxin",
    "exudate",
    "shade",
    "signal",
    "pathogen",
    "live:producer",
    "live:consumer",
    "live:decomposer",
    "live:tough",
    "dead:fresh",
    "dead:aged",
    "dead:toxic",
    "dead:litter",
    "dead:dung",
    "dead:wood",
    "host:tissue",
    "host:matter",
];

pub const RULES: &[(&str, &str)] = &[
    ("hosting", "rules/hosting.rs"),
    ("dormancy", "rules/dormancy.rs"),
    ("climate", "rules/climate.rs"),
    ("competition", "rules/competition.rs"),
    ("defence", "rules/defence.rs"),
    ("exertion", "rules/exertion.rs"),
    ("pace", "rules/pace.rs"),
    ("senses", "senses.rs"),
    ("light", "light.rs"),
    ("rot", "ecology/rot.rs"),
    ("spoilage", "ecology/spoilage.rs"),
    ("categories", "ecology/categories.rs"),
    ("guard", "ecology/guard.rs"),
    ("mutualism", "ecology/mutualism.rs"),
    ("detritus", "ecology/detritus.rs"),
    ("nutrients", "ecology/nutrients.rs"),
    ("web", "ecology/web.rs"),
    ("limits", "ecology/limits.rs"),
    ("port-admission", "mosaic/ports/admission.rs"),
    ("healing", "harm/healing.rs"),
    ("feeding", "rules/feeding.rs"),
];

pub const NATIVE_NAMESPACE: &str = "mesocosm";
pub const PROPOSED_NAMESPACE: &str = "proposed";

pub fn resolves(reference: &str) -> bool {
    let Some((scheme, name)) = reference.split_once(':') else {
        return false;
    };
    match scheme {
        "function" => {
            default_functions().contains_key(&format!("function:{name}"))
                && native_process(name)
        }
        "kind" => serde_json::from_value::<EffectKind>(serde_json::Value::String(name.into())).is_ok(),
        "rule" => RULES.iter().any(|(rule, _)| *rule == name),
        _ => false,
    }
}

pub fn native_process(name: &str) -> bool {
    Registry::native().all().any(|def| def.id.namespace == NATIVE_NAMESPACE && def.id.name == name)
}

pub fn process_name(process: &str) -> &str {
    process.split_once(':').map_or(process, |(_, name)| name)
}

pub fn is_proposed(process: &str) -> bool {
    process.split_once(':').is_some_and(|(namespace, _)| namespace == PROPOSED_NAMESPACE)
}

pub fn shape_exists(shape: &str) -> bool {
    default_shapes().contains(shape)
}

pub fn fits(process: &str, shape: &str) -> bool {
    if is_proposed(process) {
        return shape_exists(shape);
    }
    default_functions()
        .get(&format!("function:{}", process_name(process)))
        .is_some_and(|f| f.shapes.contains(shape))
}
