use super::{Driver, Product};

pub const DEFAULT_MAX_BACKLOG: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Press {
    Named(Named),
    Char(char),
}

impl Press {
    pub fn char(c: char) -> Self { Self::Char(c.to_ascii_lowercase()) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Named { Space, Enter, Tab, Escape, ArrowUp, ArrowDown, ArrowLeft, ArrowRight }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pick { Thing(u64), Place(u64), Nothing }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button { Primary, Secondary }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointed {
    pub pick: Pick,
    pub button: Button,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context {
    pub focus: Option<u64>,
    pub row: usize,
    pub dev: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputRefusal {
    Backlog { queued: usize },
    Stale { picked: u64, current: u64 },
    World(String),
}

#[derive(Clone, Debug)]
pub struct PointOffers<E> {
    source: crate::world::NativeRevision,
    revision: u64,
    button: Button,
    actions: std::collections::BTreeMap<Pick, E>,
}

impl<P: Product> Driver<P> {
    pub fn max_backlog(&self) -> usize { self.max_backlog }
    pub fn set_max_backlog(&mut self, max_backlog: usize) { self.max_backlog = max_backlog; }

    pub fn offer(&mut self, envelope: P::Envelope) -> Result<(), InputRefusal> {
        if self.queued.len() >= self.max_backlog {
            return Err(InputRefusal::Backlog { queued: self.queued.len() });
        }
        self.queue(envelope);
        Ok(())
    }

    pub fn press(&mut self, press: &Press, context: &Context) -> Result<bool, InputRefusal> {
        match self.product.press(&self.world, press, context) {
            Some(envelope) => self.offer(envelope).map(|()| true),
            None => Ok(false),
        }
    }

    pub fn current(&self, pointed: &Pointed) -> Result<Pick, InputRefusal> {
        let current = self.world.revision().map_err(InputRefusal::World)?;
        if pointed.revision != current {
            return Err(InputRefusal::Stale { picked: pointed.revision, current });
        }
        Ok(pointed.pick)
    }

    pub fn point_offers(&self, picks: impl IntoIterator<Item = Pick>, button: Button,
        context: &Context) -> Result<PointOffers<P::Envelope>, String> {
        let source = self.world.native_revision()?;
        let revision = self.world.revision()?;
        let actions = picks.into_iter().filter_map(|pick| {
            self.product.point(&self.world, pick, button, context).map(|action| (pick, action))
        }).collect();
        Ok(PointOffers { source, revision, button, actions })
    }

    pub fn point(&mut self, shown: &PointOffers<P::Envelope>, pointed: &Pointed,
        context: &Context) -> Result<bool, InputRefusal> where P::Envelope: PartialEq {
        let current = self.world.revision().map_err(InputRefusal::World)?;
        let stale = || InputRefusal::Stale { picked: pointed.revision, current };
        if shown.revision != pointed.revision || shown.button != pointed.button
            || !shown.source.same_source(&self.world.native_revision().map_err(InputRefusal::World)?) {
            return Err(stale());
        }
        let Some(action) = shown.actions.get(&pointed.pick) else { return Ok(false); };
        let now = self.product.point(&self.world, pointed.pick, pointed.button, context);
        if now.as_ref() != Some(action) { return Err(stale()); }
        self.offer(action.clone()).map(|()| true)
    }
}
