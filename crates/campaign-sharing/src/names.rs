use campaign_records::Campaign;

use crate::settings::Named;
use crate::{Kept, Shelf};

/// What keeping one name for a campaign asks for.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Naming {
    Agreed,
    /// The person changed it here.
    Tell(Campaign),
    /// The person changed it on another device.
    Follow,
}

pub(crate) fn compare(
    kept: &Kept,
    named: Option<&Named>,
    record: Option<&Campaign>,
    now: u64,
) -> Naming {
    let ours = || Campaign {
        name: kept.name.clone(),
        away: kept.away,
        set_ms: now,
    };
    let Some(record) = record else {
        return Naming::Tell(ours());
    };
    let changed = named.is_some_and(|named| (&named.here, named.away) != (&kept.name, kept.away));
    let theirs = named.is_none_or(|named| (&named.name, named.away) != (&record.name, record.away));
    match (changed, theirs) {
        // A name changed on both sides goes to the later, as the records do.
        (true, true) if record.set_ms > now => Naming::Follow,
        (true, _) if named.is_some_and(|named| named.here == kept.name) => {
            // Only putting away changed; the shared name is not the file's.
            let name = record.name.clone();
            Naming::Tell(Campaign { name, ..ours() })
        },
        (true, _) => Naming::Tell(ours()),
        (false, true) => Naming::Follow,
        (false, false) => Naming::Agreed,
    }
}

/// Moves a file to the name the person gave its campaign on another device.
pub(crate) fn follow(shelf: &impl Shelf, kept: &Kept, record: &Campaign) -> Result<Kept, String> {
    if (&kept.name, kept.away) == (&record.name, record.away) {
        return Ok(kept.clone());
    }
    let path = shelf.place(Some(&kept.path), &record.name, record.away)?;
    let placed = shelf.campaigns().into_iter().find(|held| held.path == path);
    placed.ok_or_else(|| "the renamed campaign is not where it was put".into())
}

pub(crate) fn agreed(kept: &Kept, record: &Campaign) -> Named {
    Named {
        name: record.name.clone(),
        here: kept.name.clone(),
        away: kept.away,
    }
}
