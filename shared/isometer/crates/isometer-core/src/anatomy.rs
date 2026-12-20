use crate::body::{BodyDocument, Part, PartId};

impl BodyDocument {
    pub fn living(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(|part| !part.severed)
    }

    pub fn is_living(&self, id: PartId) -> bool {
        self.part(id).is_some_and(|part| !part.severed)
    }

    pub fn children(&self, id: PartId) -> impl Iterator<Item = PartId> + '_ {
        self.parts
            .iter()
            .filter(move |part| !part.severed && part.attachment.is_some_and(|at| at.parent == id))
            .map(|part| part.id)
    }

    pub fn descendants(&self, id: PartId) -> Vec<PartId> {
        if !self.is_living(id) {
            return Vec::new();
        }
        let mut found = vec![id];
        let mut next = 0;
        while next < found.len() {
            let current = found[next];
            next += 1;
            for child in self.children(current) {
                if !found.contains(&child) {
                    found.push(child);
                }
            }
        }
        found
    }

    pub fn depth(&self, id: PartId) -> Option<u32> {
        let mut depth = 0;
        let mut current = self.part(id)?;
        while let Some(attachment) = current.attachment {
            current = self.part(attachment.parent)?;
            depth += 1;
            if depth > self.parts.len() as u32 {
                return None;
            }
        }
        Some(depth)
    }

    pub fn sever(&mut self, id: PartId) -> Vec<PartId> {
        if id == self.root || !self.is_living(id) {
            return Vec::new();
        }
        let lost = self.descendants(id);
        for part in lost.iter() {
            self.parts[part.0 as usize].severed = true;
        }
        lost
    }

    pub fn revive(&mut self, id: PartId) -> bool {
        let Some(part) = self.part(id) else {
            return false;
        };
        let parent = part.attachment.map(|a| a.parent);
        if !part.severed || !parent.is_some_and(|p| self.is_living(p)) {
            return false;
        }
        self.parts[id.0 as usize].severed = false;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Attachment, VolumeRef, Yaw};

    fn limbed() -> (BodyDocument, [PartId; 4]) {
        let mut body = BodyDocument::new(VolumeRef::from_tag(1), [2, 2, 2]);
        let link = |body: &mut BodyDocument, parent: PartId, offset: [i32; 3]| {
            body.attach(
                VolumeRef::from_tag(2),
                [3, 1, 1],
                Attachment {
                    parent,
                    offset,
                    yaw: Yaw::Zero,
                },
                None,
            )
            .expect("attaches")
        };
        let root = body.root;
        let arm = link(&mut body, root, [3, 0, 0]);
        let hand = link(&mut body, arm, [2, 0, 0]);
        let finger = link(&mut body, hand, [2, 0, 0]);
        let plate = link(&mut body, root, [0, 3, 0]);
        (body, [arm, hand, finger, plate])
    }

    #[test]
    fn children_are_the_parts_hanging_directly_off_one() {
        let (body, [arm, hand, _, plate]) = limbed();
        let root_children: Vec<_> = body.children(body.root).collect();
        assert_eq!(root_children, vec![arm, plate]);
        assert_eq!(body.children(arm).collect::<Vec<_>>(), vec![hand]);
    }

    #[test]
    fn a_subtree_is_the_part_and_everything_under_it() {
        let (body, [arm, hand, finger, _]) = limbed();
        assert_eq!(body.descendants(arm), vec![arm, hand, finger]);
        assert_eq!(
            body.descendants(finger),
            vec![finger],
            "a leaf is its own subtree"
        );
    }

    #[test]
    fn losing_an_arm_loses_the_hand_and_the_fingers() {
        let (mut body, [arm, hand, finger, plate]) = limbed();
        let lost = body.sever(arm);

        assert_eq!(lost, vec![arm, hand, finger]);
        assert!(!body.is_living(arm) && !body.is_living(hand) && !body.is_living(finger));
        assert!(body.is_living(plate), "an unrelated limb is untouched");
        assert!(body.is_living(body.root));
    }

    #[test]
    fn the_lost_stay_on_the_record() {
        let (mut body, [arm, _, _, _]) = limbed();
        let before = body.parts.len();
        body.sever(arm);

        assert_eq!(body.parts.len(), before, "nothing was removed");
        assert_eq!(body.living().count(), before - 3);
        assert!(body.part(arm).is_some(), "the arm is still nameable");
        assert_eq!(body.part(arm).map(|p| p.severed), Some(true));
    }

    #[test]
    fn severing_is_idempotent_and_the_root_is_safe() {
        let (mut body, [arm, _, _, _]) = limbed();
        assert_eq!(body.sever(arm).len(), 3);
        assert!(
            body.sever(arm).is_empty(),
            "severing twice loses nothing more"
        );
        assert!(
            body.sever(body.root).is_empty(),
            "a body without a root is not a body"
        );
        assert!(body.is_living(body.root));
    }

    #[test]
    fn depth_distinguishes_a_limb_end_from_the_trunk() {
        let (body, [arm, hand, finger, plate]) = limbed();
        assert_eq!(body.depth(body.root), Some(0));
        assert_eq!(body.depth(arm), Some(1));
        assert_eq!(body.depth(plate), Some(1));
        assert_eq!(body.depth(hand), Some(2));
        assert_eq!(body.depth(finger), Some(3));
    }

    #[test]
    fn extent_is_a_fold_over_what_survives() {
        let (mut body, [arm, _, _, _]) = limbed();
        let span_before = body.aabb().extent()[0];
        body.sever(arm);
        assert!(
            body.aabb().extent()[0] < span_before,
            "the long limb was the span"
        );
    }

    #[test]
    fn a_tombstone_revives_from_the_top_down() {
        let (mut body, [arm, hand, finger, _]) = limbed();
        body.sever(arm);
        assert!(!body.revive(hand), "the hand waits for its arm");
        assert!(body.revive(arm));
        assert!(body.is_living(arm) && !body.is_living(hand));
        assert!(body.revive(hand) && body.revive(finger));
        assert_eq!(body.living().count(), body.parts.len());
        assert!(!body.revive(arm), "a living part has nothing to revive");
        assert!(!body.revive(body.root));
    }

    #[test]
    fn severing_a_leaf_takes_only_itself() {
        let (mut body, [arm, hand, finger, _]) = limbed();
        assert_eq!(body.sever(finger), vec![finger]);
        assert!(body.is_living(arm) && body.is_living(hand));
    }
}
