use std::collections::HashMap;
use std::num::NonZeroU64;

use isometer_mesh::BodyDependencyRevision;

use crate::SubjectKey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteRevisions {
    pub anatomy: BodyDependencyRevision,
    pub appearance: u64,
    pub facing: u64,
    pub lighting: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteSource {
    pub revisions: SpriteRevisions,
    pub pose_frame: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpritePlacement {
    pub subject: SubjectKey,
    pub origin: [f32; 3],
    pub scale: f32,
}

pub struct SpriteInstance<'a, Image> {
    pub placement: SpritePlacement,
    pub image: &'a Image,
}

struct Resident<Image> {
    source: SpriteSource,
    image: Image,
}

pub struct SpriteCache<Image> {
    images: HashMap<SubjectKey, Resident<Image>>,
}

impl<Image> Default for SpriteCache<Image> {
    fn default() -> Self {
        Self {
            images: HashMap::new(),
        }
    }
}

impl<Image> SpriteCache<Image> {
    pub(crate) fn reusable(
        &self,
        subject: SubjectKey,
        revisions: SpriteRevisions,
        frame: u64,
        period: NonZeroU64,
    ) -> Option<&Image> {
        self.images
            .get(&subject)
            .filter(|entry| {
                entry.source.revisions == revisions && fresh(entry.source.pose_frame, frame, period)
            })
            .map(|entry| &entry.image)
    }

    pub(crate) fn take(&mut self, subject: SubjectKey) -> Option<Image> {
        self.images.remove(&subject).map(|entry| entry.image)
    }

    pub fn resolve<E>(
        &mut self,
        placement: SpritePlacement,
        source: SpriteSource,
        frame: u64,
        period: NonZeroU64,
        bake: impl FnOnce() -> Result<Image, E>,
    ) -> Result<Option<SpriteInstance<'_, Image>>, E> {
        let subject = placement.subject;
        let hit = self
            .reusable(subject, source.revisions, frame, period)
            .is_some();
        if !hit {
            self.images.remove(&subject);
            if !fresh(source.pose_frame, frame, period) {
                return Ok(None);
            }
            self.images.insert(
                subject,
                Resident {
                    source,
                    image: bake()?,
                },
            );
        }
        Ok(self.images.get(&subject).map(|entry| SpriteInstance {
            placement,
            image: &entry.image,
        }))
    }

    pub fn remove(&mut self, subject: SubjectKey) {
        self.images.remove(&subject);
    }

    pub fn clear(&mut self) {
        self.images.clear();
    }
}

fn fresh(pose_frame: u64, frame: u64, period: NonZeroU64) -> bool {
    frame
        .checked_sub(pose_frame)
        .is_some_and(|age| age < period.get())
}
