// SPDX-License-Identifier: MPL-2.0
use super::*;
type Access = (fn(&UiState) -> &TextInput, fn(&mut UiState) -> &mut TextInput);

pub(crate) fn field_access(key: &str) -> Option<Access> {
    macro_rules! access {
        ($key:ident) => {
            (|ui| &ui.founding.as_ref().unwrap().$key, |ui| &mut ui.founding.as_mut().unwrap().$key)
        };
    }
    Some(match key {
            "sim-world-seed" => access!(seed),
            "sim-starting-body-population" | "sim-founding-density" => access!(population),
            "sim-site-number-or-address" => access!(site_number),
            "sim-sites-across" => access!(columns),
            "sim-sites-deep" => access!(rows),
            "sim-sea-height" => access!(sea_height),
            "sim-minimum-kingdoms" => access!(kingdom_min),
            "sim-maximum-kingdoms" => access!(kingdom_max),
            "sim-minimum-lineages-per-kingdom" => access!(richness_min),
            "sim-maximum-lineages-per-kingdom" => access!(richness_max),
            "sim-founder-cohort-size" => access!(cohort),
            "sim-minimum-stock" => access!(stock_min),
            "sim-maximum-stock" => access!(stock_max),
            "sim-template-or-save-path" | "sim-body-map-path" => access!(path),
            _ => return None,
    })
}
