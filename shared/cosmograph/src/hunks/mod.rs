mod admission;
mod books;
mod conjured;
mod deeds;
mod effects;
mod held;
mod host;
mod parts;
mod sections;
mod table;
mod weld;
mod work;

#[cfg(test)]
mod tests;

pub use admission::{Admitted, Moved};
pub use books::Books;
pub use conjured::Conjured;
pub use deeds::LOT_DEBITED;
pub use effects::{Emitter, FillMode, Pushed, WorldEffect};
pub(crate) use parts::Laid;
pub use parts::{Parts, TISSUES};
pub use table::TableNeeds;
pub use sections::{Section, SectionGrid, SectionHit, SectionKey, Sections, SiteSections};

use crate::{
    Result,
    meaning::{credit, debit},
    schema::*,
    simulation::{Simulation, State},
};
use isometer_core::hunk::HunkId;
use isometer_space::{Edit, Op, hunks::MatterTo};
use work::Worked;

pub(crate) fn held(state: &State, site: Id, id: HunkId) -> Ledger {
    if let Some(link) = state.parts.get(&site).and_then(|p| p.get(&id)) {
        return parts::ledger(state, *link);
    }
    state
        .books
        .get(&site)
        .and_then(|b| b.get(&id))
        .cloned()
        .unwrap_or_default()
}

impl Simulation {
    pub fn edit_as(&mut self, site: Id, edit: Edit, by: EditBy, to: MatterTo) -> Result<()> {
        self.admit(site, &edit)?;
        self.hand(site, by)?;
        match (to, edit.op) {
            (MatterTo::Carver, _) | (MatterTo::Heap, Op::Carve) => {},
            (MatterTo::Heap, _) => return Err("only a carve heaps its matter".into()),
            (MatterTo::Source, _) => {
                return Err("matter goes back to its source only as a conjuration expires".into());
            },
            (MatterTo::Products, _) => {
                return Err("a burn's products are the fire rule's".into());
            },
        }
        if matches!(by, EditBy::Effect { .. }) && edit.op != Op::Carve {
            return Err("an effect's fill is a conjuration".into());
        }
        let w = self.work(site, &edit, by, to, false, None)?;
        self.keep(w, by)
    }

    pub(crate) fn staged_edit(&mut self, site: Id, edit: Edit, actor: Id) -> Result<()> {
        let by = EditBy::Actor(actor);
        let w = self.work(site, &edit, by, MatterTo::Carver, true, None)?;
        self.keep(w, by)
    }

    pub(crate) fn products(
        &mut self,
        site: Id,
        cells: std::collections::BTreeMap<[i64; 3], u8>,
        op: Op,
        by: EditBy,
    ) -> Result<()> {
        let (content, at) = sections::content_of(&cells);
        let edit = effects::by_content(op, &content, at);
        let w = self.work(site, &edit, by, MatterTo::Products, false, Some(content))?;
        self.keep(w, by)
    }

    pub fn edit(&mut self, site: Id, edit: Edit) -> Result<()> {
        self.edit_as(site, edit, EditBy::Dev, MatterTo::Carver)
    }

    pub fn edit_by(&mut self, actor: Id, site: Id, edit: Edit) -> Result<()> {
        self.edit_as(site, edit, EditBy::Actor(actor), MatterTo::Carver)
    }

    pub(crate) fn hand_ledger(&self, by: EditBy, gained: Ledger, paid: Ledger) -> Result<Option<(Id, Ledger)>> {
        let mut w = Worked::empty(self);
        w.gained = gained;
        w.paid = paid;
        self.ledger_after(&w, by)
    }

    pub(crate) fn hand(&self, site: Id, by: EditBy) -> Result<()> {
        if let Some(id) = by.body() {
            let member = self.state.population.get(id).ok_or("unknown actor")?;
            if !member.alive || member.resident_site() != Some(site) {
                return Err("an actor not standing in the site".into());
            }
        }
        Ok(())
    }

    fn ledger_after(&self, w: &Worked, by: EditBy) -> Result<Option<(Id, Ledger)>> {
        let Some(body) = by
            .body()
            .filter(|_| !w.gained.is_empty() || !w.paid.is_empty())
        else {
            return Ok(None);
        };
        let member = self
            .state
            .population
            .get(body)
            .ok_or("edit actor is absent")?;
        let mut ledger = member.accounts.clone();
        for (account, amount) in &w.gained {
            credit(&mut ledger, account, *amount)?;
        }
        for (account, amount) in &w.paid {
            let part_stock = crate::anatomy::books(member)
                .get(account)
                .copied()
                .unwrap_or(0)
                .checked_sub(member.accounts.get(account).copied().unwrap_or(0))
                .ok_or("edit source books mismatch")?;
            let actual = part_stock
                .checked_add(ledger.get(account).copied().unwrap_or(0))
                .ok_or("edit stock overflow")?;
            crate::projects::debit::guard_debit_at(
                &self.state,
                crate::projects::StockSource::Entity(body),
                account,
                *amount,
                actual,
            )?;
            debit(&mut ledger, account, *amount)?;
        }
        Ok(Some((body, ledger)))
    }

    fn keep(&mut self, mut w: Worked, by: EditBy) -> Result<()> {
        let ledger = self.ledger_after(&w, by)?;
        let conserved = self
            .conserved
            .checked_add(w.entered)
            .and_then(|n| n.checked_sub(w.left))
            .ok_or("matter underflow")?;
        let mut ledgers = std::collections::BTreeMap::new();
        for (site, gained) in &w.sites {
            let mut accounts = self.site(*site)?.accounts.clone();
            for (account, amount) in gained {
                credit(&mut accounts, account, *amount)?;
            }
            ledgers.insert(*site, accounts);
        }
        let lots = self.debit_lots(&w, by)?;
        for &id in w.written.keys().chain(ledgers.keys()) {
            self.retain_site(id)?;
        }
        for (site, accounts) in ledgers {
            let held = self.state.sites.get_mut(&site).expect("retained above");
            if let Some(j) = self.journal.as_mut() {
                j.site(site, held);
            }
            held.accounts = accounts;
        }
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        w.books.retain(|_, b| !b.is_empty());
        w.tables.retain(|_, t| !(t.is_bare() && t.next == 0));
        self.state.stores = w.stores;
        self.state.hunks = w.tables;
        self.state.books = w.books;
        self.state.parts = w.parts;
        self.state.sections = w.sections;
        for ((fragment, part), held) in w.ledgers {
            let e = self.state.population.lift(fragment)?;
            e.part_mut(&part)
                .ok_or("a severed part its fragment lacks")?
                .matter = held;
        }
        if let Some((body, ledger)) = ledger {
            self.state.population.lift(body)?.accounts = ledger;
        }
        self.conserved = conserved;
        let tick = self.state.tick;
        for (site, edit) in w.records {
            self.state.edits.push(Edited {
                tick,
                site,
                edit,
                by,
            });
        }
        self.settle_lots(lots, by)?;
        self.cells_touched(&w.written)
    }
}
