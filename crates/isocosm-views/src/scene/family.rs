use crate::{
    UiState,
    scene::{Leaf, MapProducer, MapSource},
    table_map,
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
type Producer = Rc<RefCell<MapProducer>>;

#[derive(Default)]
pub struct FamilyScenes {
    slots: BTreeMap<u64, Producer>,
}

impl FamilyScenes {
    pub fn producer(&mut self, key: u64, ui: &UiState) -> Option<Producer> {
        if ui.table_map_leaf() != Some(key) {
            return None;
        }
        Some(
            self.slots
                .entry(key)
                .or_insert_with(|| Rc::new(RefCell::new(MapProducer::new(MapSource::default()))))
                .clone(),
        )
    }

    pub fn sync(&mut self, ui: &UiState) {
        for (key, slot) in &self.slots {
            let mut producer = slot.borrow_mut();
            let source = producer.source_mut();
            if *key == table_map::LEAF {
                match (&mut source.family, ui.table_map_leaf()) {
                    (Some(Leaf::Map(pass)), Some(_)) => pass.sync(ui),
                    (None, None) => {},
                    (_, None) => isometer::SceneSource::retire(source),
                    (_, Some(_)) => {
                        let pass = table_map::Pass::new(ui).map(Box::new);
                        source.family = pass.map(Leaf::Map);
                    },
                }
            }
        }
    }
}
