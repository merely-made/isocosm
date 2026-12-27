use crate::{
    Result,
    meaning::{self, Named, Parties, Scene, credit, debit},
    rules::{
        Amount, Binding, BodyRules, Development, Draw, Effect, Expr, PartsOf, Process, Query, Read,
        Reading, Rules, expressing,
    },
    schema::*,
};
use std::collections::BTreeMap;

mod doing;
use doing::Doing;
pub(in crate::probe) use doing::Run;

use crate::{
    growth,
    meaning::births::{self, Lineal},
    schedule::edible,
};

pub(in crate::probe) enum Pending {
    Hatch {
        lineal: Lineal,
        clutch: bool,
        shares: Vec<u64>,
        young: Option<Key>,
        parent: Entity,
    },
    Seedling {
        lineal: Lineal,
        part: (crate::geometry::Frame, Part),
        mark: Key,
        parent: Entity,
    },
    Fragment {
        child: Entity,
    },
}

#[derive(Clone, Debug)]
pub(in crate::probe) enum Took {
    Bite(Ledger),
    Whole(PartId),
}

pub(in crate::probe) struct Acted {
    pub member: Entity,
    pub took: Option<Took>,
    pub lessons: Vec<(Key, Key, Key)>,
    pub born: Vec<Pending>,
}

pub(super) fn normalize(mut e: Entity) -> Entity {
    e.accounts.retain(|_, v| *v != 0);
    e
}

fn no_relations(_: &Key) -> Result<bool> {
    Err("the crowd keeps no relations".into())
}

pub(super) type Lineages<'a> = Option<&'a BTreeMap<Key, Lineage>>;

pub(super) struct Seen<'a> {
    pub member: Option<&'a Entity>,
    pub site: &'a Site,
    pub tick: Tick,
    pub rules: &'a Rules,
    pub lineages: Lineages<'a>,
}

impl Seen<'_> {
    fn scene(&self, part: Option<PartId>) -> Scene<'_> {
        Scene {
            actor: self.member,
            target: Named::Unnamed,
            part,
            site: self.member.is_none_or(|e| e.resident_site().is_some()).then_some(self.site),
            tick: self.tick,
            related: &no_relations,
            rules: self.rules,
            lineages: self.lineages,
        }
    }
    pub(super) fn holds(&self, q: &Query) -> Result<bool> {
        Ok(meaning::read(q, &self.scene(None))?.0)
    }
    pub(super) fn holds_for(&self, p: &Process, q: &Query) -> Result<bool> {
        let part = p.expresses().and_then(|f| expressing(self.member?, f));
        Ok(meaning::read(q, &self.scene(part))?.0)
    }
    pub(super) fn mood(&self) -> Result<i64> {
        meaning::mood(&self.scene(None))
    }
}

pub(super) struct Act<'a> {
    pub start: &'a Site,
    pub count: u64,
    pub tick: Tick,
    pub rules: &'a Rules,
    pub lineages: Lineages<'a>,
    pub draws: &'a BTreeMap<u8, u64>,
    pub seed: Option<u64>,
    pub meal: Option<(&'a Entity, &'a Ledger, Option<PartId>)>,
}

fn identity_bound(p: &Process, meal: bool) -> bool {
    let target = |b: &Binding| *b == Binding::Target;
    let individual_birth = |e: &Effect| matches!(e, Effect::Birth { scatter, brood, .. } if scatter.is_some() || *brood > 1);
    p.risk.is_some()
        || (p.target.is_some() && !meal)
        || p.note
        || p.commitments.iter().chain(&p.effects).any(|e| individual_birth(e) || e.branches().any(individual_birth))
        || p.requires.iter().any(|q| {
            let reads = match q {
                Query::SoilContact(_) | Query::PocketVacant | Query::Related { .. } | Query::Members { .. } | Query::MembersBelow { .. } | Query::MembersPer { .. }
                | Query::MembersPerHead { .. }
                | Query::FoodPerHead { .. }
                | Query::EdiblePerHead { .. }
                | Query::Sensed { .. } => return true,
                Query::Project { .. } | Query::ProjectDecision
                | Query::InstitutionDecision | Query::Institution { .. } => return true,
                Query::Alive(b) => target(b),
                Query::Trait { who, .. }
                | Query::Account { who, .. }
                | Query::Below { who, .. }
                | Query::Part { who, .. }
                | Query::Holds { who, .. }
                | Query::HoldsBelow { who, .. }
                | Query::Wounded { who, .. }
                | Query::Pocket { who, .. }
        | Query::Trades { who, .. }
        | Query::Takes { who, .. }
                | Query::Routes { who, .. } => target(who),
                Query::Supplies { from, to, .. } => target(from) || target(to),
                Query::Age { .. }
                | Query::Condition { .. }
                | Query::Mood { .. }
                | Query::MoodBelow { .. } | Query::MigrationMotive { .. }
                | Query::Expresses { .. } => false,
                Query::EmptyBody | Query::FixingCanopy | Query::FixingShare { .. } => false,
                Query::Computed(x) => x.reads().iter().any(|u| target(&u.body())),
            };
            reads && !meal
        })
}

pub(super) fn binds_target(q: &Query) -> bool {
    match q {
        Query::SoilContact(kind) => *kind == crate::ecology::soil::Contact::Root,
        Query::PocketVacant | Query::Related { .. } => true,
        Query::Alive(who) => *who == Binding::Target,
        Query::Trait { who, .. }
        | Query::Account { who, .. }
        | Query::Below { who, .. }
        | Query::Part { who, .. }
        | Query::Holds { who, .. }
        | Query::HoldsBelow { who, .. }
        | Query::Wounded { who, .. }
        | Query::Pocket { who, .. }
        | Query::Trades { who, .. }
        | Query::Takes { who, .. }
        | Query::Routes { who, .. } => *who == Binding::Target,
        Query::Supplies { from, to, .. } => [from, to].contains(&&Binding::Target),
        Query::Computed(x) => x.reads().iter().any(|u| u.body() == Binding::Target),
        _ => false,
    }
}

fn reads_site(q: &Query) -> bool {
    matches!(
        q,
        Query::Account {
            who: Binding::Place,
            ..
        } | Query::Below {
            who: Binding::Place,
            ..
        } | Query::Holds {
            who: Binding::Place,
            ..
        } | Query::Condition { .. }
            | Query::Mood { .. }
            | Query::MoodBelow { .. } | Query::MigrationMotive { .. }
    )
}

pub(super) fn site_free(p: &Process) -> bool {
    let takes = |e: &Effect| {
        matches!(
            e,
            Effect::Transfer {
                from: Binding::Place,
                ..
            } | Effect::Transform {
                who: Binding::Place,
                ..
            }
        )
    };
    !p.requires.iter().any(reads_site) && !p.commitments.iter().chain(&p.effects).any(takes)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply(
    p: &Process,
    e: &Entity,
    start: &Site,
    site: &mut Site,
    count: u64,
    tick: Tick,
    (rules, lineages): (&Rules, Lineages),
    run: Run,
) -> Result<Option<Entity>> {
    let draws = BTreeMap::new();
    let a = Act {
        start,
        count,
        tick,
        rules,
        lineages,
        draws: &draws,
        seed: None,
        meal: None,
    };
    Ok(act(p, e, site, run, a)?.map(|done| done.member))
}

pub(super) fn meal_of(p: &Process) -> Option<&Effect> {
    let first = p.effects.first()?;
    let Effect::When {
        then, otherwise, ..
    } = first
    else {
        return matches!(first, Effect::Eat { .. }).then_some(first);
    };
    let alike = |a: &Effect, b: &Effect| match (a, b) {
        (
            Effect::Eat {
                from,
                amount,
                into,
                of,
                ..
            },
            Effect::Eat {
                from: f,
                amount: m,
                into: i,
                of: o,
                ..
            },
        ) => from == f && amount == m && into == i && of == o,
        _ => false,
    };
    match (then.as_slice(), otherwise.as_slice()) {
        ([a], [b]) if alike(a, b) => Some(a),
        _ => None,
    }
}

pub(super) fn act(
    p: &Process,
    e: &Entity,
    site: &mut Site,
    mut run: Run,
    a: Act,
) -> Result<Option<Acted>> {
    if p.port_feeding.as_ref().is_some_and(|f| f.meal.is_some()) {
        return Err("partitioned intake requires the native individual/grouped runner".into());
    }
    let varied_birth = |e: &Effect| matches!(e, Effect::Birth { .. });
    if identity_bound(p, a.meal.is_some())
        || (a.rules.inherited_variation != 0 && p.commitments.iter().chain(&p.effects)
            .any(|e| varied_birth(e) || e.branches().any(varied_birth)))
    {
        return Err(format!(
            "{} depends on identity; it runs individually",
            p.id
        ));
    }
    let seen = Seen {
        member: Some(e),
        site: a.start,
        tick: a.tick,
        rules: a.rules,
        lineages: a.lineages,
    };
    for q in p.requires.iter().filter(|q| !binds_target(q)) {
        if !seen.holds_for(p, q).unwrap_or(false) {
            return Ok(None);
        }
    }
    let intake = match p.feeding_part(e) {
        Ok(part) => part,
        Err(_) => return Ok(None),
    };
    let mut left = match &run {
        Run::Act(shares) => (*shares).clone(),
        Run::Plan(_) | Run::Free => Ledger::new(),
    };
    let mut doing = Doing {
        upkeep: crate::climate::upkeep_of(&p.id).is_some(),
        tick: a.tick,
        rules: a.rules,
        lineages: a.lineages,
        member: e.clone(),
        part: p.expresses().and_then(|f| expressing(e, f)),
        intake,
        port_feeding: p.port_feeding.clone(),
        site_id: e.place,
        site: site.clone(),
        seen: a.start.clone(),
        count: a.count,
        prey: a.meal.map(|(prey, _, _)| prey.clone()),
        portion: a.meal.map(|(_, portion, _)| portion.clone()),
        bitten: a.meal.and_then(|(_, _, part)| part),
        bound: false,
        kept: BTreeMap::new(),
        caps: [None, None],
        draws: a.draws,
        seed: a.seed,
        took: None,
        lessons: vec![],
        born: vec![],
    };
    let effects: Vec<&Effect> = p.commitments.iter().chain(&p.effects).collect();
    if !doing.run(&effects, a.rules, &mut run, &mut left)? {
        return Ok(None);
    }
    *site = doing.site;
    Ok(Some(Acted {
        member: normalize(doing.member),
        took: doing.took,
        lessons: doing.lessons,
        born: doing.born,
    }))
}

pub(super) fn holds_on(
    p: &Process,
    (e, target): (&Entity, &Entity),
    related: &dyn Fn(&Key) -> Result<bool>,
    a: &Act,
) -> bool {
    let scene = Scene {
        actor: Some(e),
        target: Named::Found(target),
        part: p.expresses().and_then(|f| expressing(e, f)),
        site: e.resident_site().map(|_| a.start),
        tick: a.tick,
        related,
        rules: a.rules,
        lineages: a.lineages,
    };
    p.requires
        .iter()
        .all(|q| meaning::read(q, &scene).is_ok_and(|(held, _)| held))
        && p.port_feeding.as_ref().is_none_or(|_| a.lineages.is_some_and(|lines| {
            p.admits_meal(e, target, a.rules, lines)
        }))
}

pub(super) fn act_on(
    p: &Process,
    (e, target): (&Entity, &Entity),
    related: &dyn Fn(&Key) -> Result<bool>,
    site: &mut Site,
    a: Act,
) -> Result<Option<(Acted, Entity)>> {
    if p.risk.is_some() || p.note {
        return Err(format!(
            "{} depends on identity; it runs individually",
            p.id
        ));
    }
    if !holds_on(p, (e, target), related, &a) {
        return Ok(None);
    }
    let part = p.expresses().and_then(|f| expressing(e, f));
    let intake = match p.feeding_part(e) {
        Ok(part) => part,
        Err(_) => return Ok(None),
    };
    let mut doing = Doing {
        upkeep: crate::climate::upkeep_of(&p.id).is_some(),
        tick: a.tick,
        rules: a.rules,
        lineages: a.lineages,
        member: e.clone(),
        part,
        intake,
        port_feeding: p.port_feeding.clone(),
        site_id: e.place,
        site: site.clone(),
        seen: a.start.clone(),
        count: 1,
        prey: Some(target.clone()),
        portion: None,
        bitten: None,
        bound: true,
        kept: BTreeMap::new(),
        caps: [None, None],
        draws: a.draws,
        seed: a.seed,
        took: None,
        lessons: vec![],
        born: vec![],
    };
    let effects: Vec<&Effect> = p.commitments.iter().chain(&p.effects).collect();
    if !doing.run(&effects, a.rules, &mut Run::Free, &mut Ledger::new())? {
        return Ok(None);
    }
    *site = doing.site;
    let target = normalize(doing.prey.take().expect("bound above"));
    let acted = Acted {
        member: normalize(doing.member),
        took: None,
        lessons: doing.lessons,
        born: doing.born,
    };
    Ok(Some((acted, target)))
}

pub(super) fn slots(p: &Process) -> Result<BTreeMap<u8, u64>> {
    fn walk(x: &Expr, slots: &mut BTreeMap<u8, u64>) -> Result<()> {
        if let Expr::Draw { below, slot } = x
            && *slots.entry(*slot).or_insert(*below) != *below
        {
            return Err(format!("slot {slot} is drawn under two bounds"));
        }
        x.children().into_iter().try_for_each(|c| walk(c, slots))
    }
    let mut slots = BTreeMap::new();
    let top = || p.commitments.iter().chain(&p.effects);
    for e in top().chain(top().flat_map(Effect::branches)) {
        if let Some(x) = e.computed() {
            walk(x, &mut slots)?;
        }
        for a in e.amounts() {
            if let Amount::Computed(x) = a {
                walk(x, &mut slots)?;
            }
        }
    }
    Ok(slots)
}

pub(super) fn mouthful(
    p: &Process,
    e: &Entity,
    start: &Site,
    (rules, lineages): (&Rules, Lineages),
) -> Result<u64> {
    let Some(Effect::Eat { amount, .. }) = meal_of(p) else {
        return Err(format!("{} feeds by eating its target first", p.id));
    };
    let draws = BTreeMap::new();
    let mut doing = Doing {
        upkeep: crate::climate::upkeep_of(&p.id).is_some(),
        tick: 0,
        rules,
        lineages,
        member: e.clone(),
        part: p.expresses().and_then(|f| expressing(e, f)),
        intake: p.feeding_part(e)?,
        port_feeding: p.port_feeding.clone(),
        site_id: e.place,
        site: start.clone(),
        seen: start.clone(),
        count: 1,
        prey: None,
        portion: None,
        bitten: None,
        bound: false,
        kept: BTreeMap::new(),
        caps: [None, None],
        draws: &draws,
        seed: None,
        took: None,
        lessons: vec![],
        born: vec![],
    };
    doing
        .compute(|r, d, parts| amount.resolve(r, d, parts))?
        .resolved()
}
