use crate::{GameState, ItemId, ItemLocation};
use isometer_core::PartId;
use crate::identity::{BodyRevisionId, SubjectId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttachmentView {
    pub item: ItemId,
    pub part: PartId,
    pub anatomy_revision: Option<BodyRevisionId>,
    pub current: bool,
}

impl GameState {
    pub fn attachments(&self, subject: SubjectId) -> Vec<AttachmentView> {
        let historical = self.anatomies().get(subject);
        let current = self.current_anatomy(subject).ok();
        self.items()
            .carried_by(subject)
            .filter_map(|item| {
                let ItemLocation::Attached { part, .. } = item.location else {
                    return None;
                };
                Some(AttachmentView {
                    item: item.id,
                    part,
                    anatomy_revision: historical.map(|record| record.revision),
                    current: current.is_some_and(|record| {
                        record.document.part(part).is_some_and(|part| !part.severed)
                    }),
                })
            })
            .collect()
    }
}
