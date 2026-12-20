use super::{Parties, convert, spend};
use crate::{Result, anatomy, growth, pooling, rules::*, schema::*, switching};

#[derive(Default)]
pub(crate) struct Grown {
    pub paid: Ledger,
    pub taken: Vec<(Ledger, Key, u64)>,
    pub spilled: Vec<(Key, u64)>,
}

pub(crate) fn grow(
    p: &mut impl Parties,
    rules: &Rules,
    from: &Key,
    into: &Key,
    conversion: Conversion,
) -> Result<Grown> {
    let mut grown = Grown::default();
    let lineage = p.body(Binding::Actor)?.lineage.clone();
    let development = p.development(&lineage)?;
    let kingdom = p.kingdom(&lineage);
    let anatomy::Own {
        tissue, reserve, ..
    } = anatomy::own(rules, &lineage);
    let Some(tissue) = tissue else {
        return Err(format!("{lineage} has no tissue to grow"));
    };
    if development.grammar.is_some() {
        let (now, crowd) = (p.tick(), p.crowd(&lineage));
        let body = p.body(Binding::Actor)?;
        let shown = switching::situation(rules, body, now, crowd, reserve.as_ref());
        if switching::reread(&development, body, &shown) {
            for (key, n) in switching::resorb(rules, &development, body)? {
                let room = match &reserve {
                    Some(r) => p.room(Binding::Actor, r)?,
                    None => 0,
                };
                let put = n.min(room);
                if let (Some(r), true) = (&reserve, put > 0) {
                    p.give(Binding::Actor, r, put)?;
                }
                if n > put {
                    p.give(Binding::Place, into, n - put)?;
                    grown.spilled.push((key, n - put));
                }
            }
        }
    }
    if let (true, Some(r)) = (development.grammar.is_some(), &reserve) {
        let body = p.body(Binding::Actor)?;
        let stage = switching::staged(&development, body).into_owned();
        pooling::share(rules, &stage, body, r);
    }
    let pay: Vec<Key> = reserve.into_iter().chain([tissue.clone()]).collect();
    loop {
        let hand = p.held(Binding::Actor, from)?;
        if hand == 0 {
            break;
        }
        let body = p.body(Binding::Actor)?;
        if anatomy::room(body, rules, &tissue) > 0 {
            break;
        }
        let Some((frame, part)) = growth::lacking(rules, &development, body)? else {
            break;
        };
        let price = growth::price(rules, &kingdom, &frame, &part);
        let funds: u64 = pay
            .iter()
            .map(|k| anatomy::held(body, rules, k))
            .fold(0, u64::saturating_add);
        if funds < price {
            break;
        }
        body.add_part(&frame, part)?;
        for (key, paid) in spend(p, &pay, Binding::Place, Some(into), price)? {
            *grown.paid.entry(key).or_default() += paid;
        }
        let room = p.room(Binding::Actor, &tissue)?;
        let fill = room.min(p.held(Binding::Actor, from)?);
        if fill > 0 {
            let taken = convert(
                p,
                rules,
                Binding::Actor,
                (std::slice::from_ref(from), &tissue),
                fill,
                conversion,
            )?;
            grown.taken.push((taken, tissue.clone(), fill));
        }
    }
    Ok(grown)
}
