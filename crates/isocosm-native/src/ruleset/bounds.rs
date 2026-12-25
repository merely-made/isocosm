use super::State;
use isocosm_core::FieldValue;

const MOST: i64 = 1_000_000_000;
const TICKS: &str = "ars:made";

fn tame(value: &mut FieldValue) {
    match value {
        FieldValue::Int(n) => *n = (*n).clamp(-MOST, MOST),
        FieldValue::List(items) => items.iter_mut().for_each(tame),
        FieldValue::Map(map) => map.values_mut().for_each(tame),
        FieldValue::Text(_) | FieldValue::Bool(_) | FieldValue::Float(_) => {},
    }
}

pub(super) fn settle(state: &mut State) {
    for sheet in state.sheets.values_mut() {
        for (_, value) in sheet.fields.iter_mut().filter(|(key, _)| key.as_str() != TICKS) {
            tame(value);
        }
    }
    let stats = state.inventories.values_mut()
        .flat_map(|inventory| inventory.items.values_mut())
        .flat_map(|item| item.modifiers.iter_mut())
        .flat_map(|modifier| modifier.stats.values_mut());
    for value in stats {
        *value = (*value).clamp(-MOST, MOST);
    }
}
