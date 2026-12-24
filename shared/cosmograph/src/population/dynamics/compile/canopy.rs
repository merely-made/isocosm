use super::*;
use std::{cmp::Ordering, sync::OnceLock};

/// The lit canopy of a body at each holding of tissue, from nought to all it has room for:
/// the canopy of the body the handoff would lay at that holding, one `give` or `take` from
/// the body as it stood when first met. A holding is laid when it is first read.
#[derive(Debug)]
pub(in super::super) struct Canopy {
    body: Option<Arc<Entity>>,
    tissue: Key,
    projected: bool,
    budget: u32,
    held: u64,
    lit: Box<[OnceLock<u64>]>,
}

impl Canopy {
    /// The most tissue a curve follows; a body holding more fixes at its kind's own rate.
    const MOST: u64 = 255;

    pub(in super::super) fn of(e: &Arc<Entity>, tissue: &str, projected: bool, budget: u32, held: u64, room: u64) -> Option<Arc<Self>> {
        if held > Self::MOST {
            return None;
        }
        let top = held.saturating_add(room).min(Self::MOST);
        let lit = (0..=top).map(|_| OnceLock::new()).collect();
        Some(Arc::new(Self { body: Some(Arc::clone(e)), tissue: tissue.into(), projected, budget, held, lit }))
    }

    /// A curve already read at every holding.
    #[cfg(test)]
    pub(in super::super) fn known(lit: impl IntoIterator<Item = u64>) -> Arc<Self> {
        let lit = lit.into_iter().map(OnceLock::from).collect();
        Arc::new(Self { body: None, tissue: Key::new(), projected: false, budget: 0, held: 0, lit })
    }

    /// The lit canopy at `holds`, or at the most the curve follows. A holding the body
    /// cannot be laid at reads as the one below it.
    pub(in super::super) fn at(&self, rules: &Rules, holds: u64) -> u64 {
        let Some(last) = self.lit.len().checked_sub(1) else { return 0 };
        let top = usize::try_from(holds).map_or(last, |at| at.min(last));
        let mut at = top;
        let lit = loop {
            if let Some(lit) = self.lit[at].get().copied().or_else(|| self.laid(rules, at as u64)) {
                break lit;
            }
            if at == 0 {
                break 0;
            }
            at -= 1;
        };
        for cell in &self.lit[at..=top] {
            let _ = cell.set(lit);
        }
        lit
    }

    /// The canopy of the body laid at `holds`, if it can be laid there.
    fn laid(&self, rules: &Rules, holds: u64) -> Option<u64> {
        let e = self.body.as_deref()?;
        let lit = |body: &Entity| traits::capture(body, &self.tissue, self.projected, self.budget).0;
        let mut body;
        let laid = match holds.cmp(&self.held) {
            Ordering::Equal => return Some(lit(e)),
            Ordering::Less => {
                body = e.clone();
                anatomy::take(&mut body, rules, &self.tissue, self.held - holds)
            },
            Ordering::Greater => {
                body = e.clone();
                anatomy::give(&mut body, rules, &self.tissue, holds - self.held)
            },
        };
        matches!(laid, Some(Ok(_))).then(|| lit(&body))
    }
}
