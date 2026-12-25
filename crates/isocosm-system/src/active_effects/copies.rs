use super::*;

fn recast(records: &mut Records, id: u64, caster: TokenId) {
    if let Some(effect) = records.effects.get_mut(&id) {
        effect.caster = caster;
    }
    for cast in records.casts.iter_mut().filter(|cast| cast.effect == Some(id)) {
        cast.request.caster = caster;
    }
}

fn retarget(records: &mut Records, id: u64, target: TokenId) {
    if let Some(effect) = records.effects.get_mut(&id) {
        effect.target = Target::Creature(target);
    }
    for cast in records.casts.iter_mut().filter(|cast| cast.effect == Some(id)) {
        cast.request.target = Target::Creature(target);
    }
}

fn lasting(records: &Records, wanted: impl Fn(&Active) -> bool) -> Vec<u64> {
    let running = records.effects.values().filter(|effect| effect.ended.is_none());
    running.filter(|effect| wanted(effect)).map(|effect| effect.id).collect()
}

fn owned(effect: &Active, body: TokenId, items: &BTreeSet<ItemId>) -> bool {
    match &effect.target {
        Target::Creature(id) => *id == body,
        Target::Item(id) => items.contains(id),
    }
}

pub fn copy_creature(
    map: &mut MapDocument,
    from: TokenId,
    to: TokenId,
    items: &BTreeMap<ItemId, ItemId>,
) -> Result<u64, String> {
    let Some(mut records) = Records::read(map)? else { return Ok(0) };
    let first = records.next_id;
    let held: BTreeSet<ItemId> = items.keys().cloned().collect();
    for id in lasting(&records, |effect| owned(effect, from, &held)) {
        let mut copy = records.effects[&id].clone();
        copy.id = records.next_id;
        records.next_id = records.next_id.checked_add(1).ok_or("active effect identity overflow")?;
        if copy.caster == from {
            copy.caster = to;
        }
        copy.target = match copy.target {
            Target::Creature(_) => Target::Creature(to),
            Target::Item(item) => Target::Item(items[&item].clone()),
        };
        records.effects.insert(copy.id, copy);
    }
    for id in lasting(&records, |effect| effect.caster == from && !owned(effect, from, &held)) {
        recast(&mut records, id, to);
    }
    records.store(map)?;
    Ok(first)
}

pub struct Settled<'a> {
    pub copy: TokenId,
    pub to: TokenId,
    pub first: u64,
    pub kept: bool,
    pub copy_items: &'a BTreeSet<ItemId>,
    pub items: &'a BTreeSet<ItemId>,
}

pub fn settle_copy(map: &mut MapDocument, settled: &Settled) -> Result<(), String> {
    let Some(mut records) = Records::read(map)? else { return Ok(()) };
    let Settled { copy, to, first, kept, copy_items, items } = *settled;
    let now = records.tick;
    let (body, held) = if kept { (to, items) } else { (copy, copy_items) };
    for id in lasting(&records, |effect| owned(effect, body, held)) {
        if let Some(effect) = records.effects.get_mut(&id) {
            effect.ended = Some((now, End::Dismissed));
        }
    }
    for id in lasting(&records, |effect| effect.target == Target::Creature(copy)) {
        retarget(&mut records, id, to);
    }
    for id in lasting(&records, |effect| effect.caster == copy && (kept || effect.id < first)) {
        recast(&mut records, id, to);
    }
    records.store(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enlarge(id: u64, caster: u32, target: u32) -> Active {
        let definition = Definitions::builtin().unwrap().get("dnd5:enlarge-reduce").unwrap().clone();
        Active {
            id,
            rank: definition.level,
            concentration: definition.concentration,
            definition,
            caster: TokenId(caster),
            target: Target::Creature(TokenId(target)),
            size_change: 0,
            penetration: None,
            started: 5,
            expires: 1_000,
            suppressed_by: BTreeSet::new(),
            ended: None,
        }
    }

    fn map(effects: Vec<Active>) -> MapDocument {
        let mut map = MapDocument::new("effects", 1, 1);
        let records = Records {
            version: VERSION,
            tick: 20,
            tick_microseconds: 1,
            next_id: effects.iter().map(|effect| effect.id).max().unwrap_or(0) + 1,
            effects: effects.into_iter().map(|effect| (effect.id, effect)).collect(),
            casts: Vec::new(),
        };
        records.store(&mut map).unwrap();
        map
    }

    fn running(map: &MapDocument) -> Vec<(u32, u32)> {
        let records = Records::read(map).unwrap().unwrap();
        let mut held: Vec<(u32, u32)> = records
            .effects
            .values()
            .filter(|effect| effect.ended.is_none())
            .map(|effect| match effect.target {
                Target::Creature(target) => (effect.caster.0, target.0),
                Target::Item(_) => (effect.caster.0, 0),
            })
            .collect();
        held.sort();
        held
    }

    fn settle(map: &mut MapDocument, kept: bool) {
        let none = BTreeSet::new();
        let settled = Settled {
            copy: TokenId(9), to: TokenId(1), first: 3, kept, copy_items: &none, items: &none,
        };
        settle_copy(map, &settled).unwrap();
    }

    #[test]
    fn a_copy_takes_up_the_spells_their_character_keeps_going() {
        let mut map = map(vec![enlarge(1, 1, 1), enlarge(2, 1, 2), enlarge(3, 2, 1)]);
        let first = copy_creature(&mut map, TokenId(1), TokenId(9), &BTreeMap::new()).unwrap();
        assert_eq!(first, 4);
        assert_eq!(running(&map), [(1, 1), (2, 1), (2, 9), (9, 2), (9, 9)]);
    }

    #[test]
    fn keeping_the_copys_story_moves_its_effects_and_leaving_it_out_ends_them() {
        let effects = vec![enlarge(1, 1, 1), enlarge(2, 9, 2), enlarge(3, 2, 9), enlarge(4, 9, 3)];
        let mut kept = map(effects.clone());
        settle(&mut kept, true);
        assert_eq!(running(&kept), [(1, 2), (1, 3), (2, 1)]);
        let mut left = map(effects);
        settle(&mut left, false);
        assert_eq!(running(&left), [(1, 1), (1, 2), (9, 3)]);
    }
}
