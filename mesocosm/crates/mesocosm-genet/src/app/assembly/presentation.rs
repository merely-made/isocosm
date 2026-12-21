use super::*;
use crate::app::reading::CommittedSubject;
use cambium_rootstock::{PreparedPresentationObserver, PresentedFrame};
use mesocosm_runtime::continuation::LoopReading;

fn profile_time_us() -> Option<u128> {
    static PROFILE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    PROFILE
        .get_or_init(|| std::env::var_os("MESOCOSM_PROFILE_ACTIVE").is_some_and(|v| v == "1"))
        .then(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_micros()
        })
}

pub(super) fn profile_camera_key(key: &Key, phase: &str) {
    let name = match key {
        Key::Character(c) if matches!(c.as_str(), "z" | "Z" | "v" | "V") => c.as_str(),
        Key::Named(NamedKey::ArrowLeft) => "left",
        Key::Named(NamedKey::ArrowRight) => "right",
        _ => return,
    };
    if let Some(now) = profile_time_us() {
        eprintln!("[mesocosm-key] unix_us={now} phase={phase} key={name}");
    }
}

pub(super) struct Facts {
    pub subject: Option<CommittedSubject>,
    pub actions: Option<mesocosm_runtime::runtime::PointOffers>,
    pub picture: Option<Rc<crate::borrowed_section::Snapshot>>,
    continuation: Option<LoopReading>,
    pub(super) lifetime: u64,
}
pub(super) struct Accepted {
    pub stamp: PresentedFrame,
    pub facts: Facts,
}
#[derive(Default)]
pub(super) struct Publication {
    pending: Rc<RefCell<Option<Accepted>>>,
    pub accepted: Option<Accepted>,
}

impl State {
    fn presentation_facts(&self) -> Facts {
        let picture = self.picture.snapshot();
        let actions = picture.as_ref().and_then(|shown| {
            let runtime = &self.host.runtime;
            if shown.revision? != runtime.revision().ok()?
                || self.committed.as_ref()?.native != runtime.world().native_revision().ok()? {
                return None;
            }
            let scene = &shown.scene;
            let bodies = scene.bodies.iter().map(|body| Pick::Thing(body.id));
            let mut sites = std::collections::BTreeSet::from([scene.site]);
            if let Some(chart) = &scene.window.chart {
                let side = chart.side();
                let tile = |x: i64| (x + side / 2).div_euclid(side);
                sites.extend(chart.visible(scene.window.min.map(tile), scene.window.max.map(tile))
                    .map(|(_, tile)| tile.site));
            }
            runtime.point_offers(bodies.chain(sites.into_iter().map(Pick::Place)), &self.host.input_context()).ok()
        });
        Facts {
            subject: self.committed.clone(),
            actions,
            picture,
            continuation: self.host.prepared_continuation(),
            lifetime: self.picture.lifetime(),
        }
    }
    pub(super) fn prepare_publication(
        &self,
        proposed: PresentedFrame,
    ) -> PreparedPresentationObserver {
        let facts = self.presentation_facts();
        let lifetime = facts.lifetime;
        let handle = self.picture.clone();
        let sink = self.presentation.pending.clone();
        PreparedPresentationObserver::new(move |actual| {
            if actual == proposed {
                if let Some(now) = profile_time_us()
                    && let Some(subject) = &facts.subject
                    && let Some(camera) = facts.picture.as_ref().and_then(|p| p.presentation.as_ref())
                {
                    eprintln!(
                        "[mesocosm-presented] unix_us={now} frame={} native={} camera={:?} view={:?} centre={:?}",
                        actual.sequence, subject.native.sequence(), camera.mode, camera.looking.view, camera.centre
                    );
                }
                *sink.borrow_mut() = Some(Accepted {
                    stamp: actual,
                    facts,
                });
            }
        })
        .while_valid(move || handle.is_lifetime(lifetime))
    }
    pub(super) fn adopt_presentation(&mut self) {
        let Some(accepted) = self.presentation.pending.borrow_mut().take() else {
            return;
        };
        if !self.picture.is_lifetime(accepted.facts.lifetime) {
            return;
        }
        self.host.frames += 1;
        self.host
            .mark_continuation_presented(accepted.facts.continuation.clone());
        let same_cut = self
            .committed
            .as_ref()
            .zip(accepted.facts.subject.as_ref())
            .is_some_and(|(desired, shown)| {
                desired.native == shown.native
                    && desired.revision == shown.revision
                    && desired.selection == shown.selection
            });
        if same_cut {
            let followed = self.host.followed();
            let selected = self.host.inspection.selected;
            self.host.inspection.update(followed, |selection| {
                self.producer.borrow_mut().validate_selection(selection)
            });
            self.refresh_required |= selected != self.host.inspection.selected;
        }
        self.presentation.accepted = Some(accepted);
    }
}

#[cfg(test)]
pub(super) mod tests;
