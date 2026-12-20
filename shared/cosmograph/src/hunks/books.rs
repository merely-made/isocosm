use crate::{Result, meaning::credit, schema::*};
use isometer_core::hunk::{HunkContent, HunkId};
use std::collections::BTreeMap;

pub type Books = BTreeMap<Id, BTreeMap<HunkId, Ledger>>;

pub(crate) type Counts = BTreeMap<u8, u64>;

pub(crate) fn counts(content: &HunkContent) -> Counts {
    let mut out = Counts::new();
    for (_, m) in content.solid() {
        *out.entry(m).or_default() += 1;
    }
    out
}

pub(crate) fn of_cells(counts: &Counts, materials: &[Material]) -> Result<Ledger> {
    let mut out = Ledger::new();
    for (m, n) in counts {
        let material = materials
            .get(usize::from(*m))
            .ok_or("a voxel of no material")?;
        if let (Some(density), Some(account)) = (material.density, &material.account) {
            credit(
                &mut out,
                account,
                n.checked_mul(density).ok_or("matter overflow")?,
            )?;
        }
    }
    Ok(out)
}

pub(crate) fn divide(
    amount: u64,
    weights: &[u64],
    seed: u64,
    site: Id,
    parent: HunkId,
    account: &str,
) -> Vec<u64> {
    let total: u128 = weights.iter().map(|w| u128::from(*w)).sum();
    let mut out = vec![0; weights.len()];
    if total == 0 {
        if let Some(first) = out.first_mut() {
            *first = amount;
        }
        return out;
    }
    let mut rest = Vec::with_capacity(weights.len());
    for (i, w) in weights.iter().enumerate() {
        let product = u128::from(*w) * u128::from(amount);
        out[i] = (product / total) as u64;
        let tie = crate::draw(
            seed,
            &format!("hunk-books:{account}"),
            &[site, parent.0, i as u64],
        );
        rest.push((product % total, tie, i));
    }
    let given: u64 = out.iter().sum();
    rest.sort_unstable_by(|a, b| b.cmp(a));
    for (_, _, i) in rest.into_iter().take((amount - given) as usize) {
        out[i] += 1;
    }
    out
}

pub(crate) fn split(
    books: &Ledger,
    pieces: &[Counts],
    materials: &[Material],
    seed: u64,
    site: Id,
    parent: HunkId,
) -> Result<Vec<Ledger>> {
    let mut out = vec![Ledger::new(); pieces.len()];
    for (account, amount) in books {
        let of = |c: &Counts| -> u64 {
            c.iter()
                .filter_map(|(m, n)| {
                    let x = materials.get(usize::from(*m))?;
                    (x.account.as_ref() == Some(account))
                        .then(|| n.saturating_mul(x.density.unwrap_or(1)))
                })
                .fold(0u64, u64::saturating_add)
        };
        let mut weights: Vec<u64> = pieces.iter().map(of).collect();
        if weights.iter().all(|w| *w == 0) {
            weights = pieces.iter().map(|c| c.values().sum()).collect();
        }
        for (i, share) in divide(*amount, &weights, seed, site, parent, account)
            .into_iter()
            .enumerate()
        {
            if share > 0 {
                credit(&mut out[i], account, share)?;
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) fn sum<'a>(ledgers: impl IntoIterator<Item = &'a Ledger>) -> Result<Ledger> {
    let mut out = Ledger::new();
    for ledger in ledgers {
        for (account, amount) in ledger {
            credit(&mut out, account, *amount)?;
        }
    }
    Ok(out)
}
