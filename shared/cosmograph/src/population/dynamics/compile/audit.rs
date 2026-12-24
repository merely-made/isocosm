use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Family {
    Upkeep,
    Death,
    Age,
    Hazard,
    Birth,
    Feed,
    Produce,
    Exchange,
    Assimilate,
    Tuned,
    Dung,
    Wake,
}

pub(super) fn kind(q: &Query) -> String {
    format!("{q:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default().to_string()
}

pub(super) fn known(family: Family, p: &Process, tissue: &str) -> Result<()> {
    use Family::*;
    if !p.commitments.is_empty() || (p.risk.is_some() && !matches!(family, Hazard | Wake)) {
        return Err(format!("{}: a commitment or a risk the day cannot count", p.id));
    }
    for q in &p.requires {
        let read = match q {
            Query::Alive(Binding::Actor) | Query::Trait { who: Binding::Actor, .. } => true,
            Query::Takes { who: Binding::Actor, .. } => family == Dung,
            Query::Trades { who: Binding::Actor, .. } => family == Tuned,
            Query::FixingCanopy | Query::FixingShare { .. } => matches!(family, Produce | Exchange),
            Query::Supplies { .. } => family == Exchange,
            Query::Age { .. } => matches!(family, Age | Hazard | Birth),
            Query::Below { who: Binding::Actor, key, amount } if key == tissue => match family {
                Death => *amount == 1,
                Feed | Dung => true,
                _ => false,
            },
            Query::Account { who: Binding::Actor, key, .. } => match family {
                Birth | Exchange => key == tissue,
                Assimilate => true,
                _ => false,
            },
            Query::Account { who: Binding::Place, .. } => matches!(family, Produce | Exchange | Tuned | Dung),
            Query::Sensed { reading, .. } => {
                matches!(family, Produce | Exchange) && matches!(reading.as_str(), "sense:light-share" | "sense:soil-share")
            },
            Query::Computed(_) => family == Tuned,
            Query::Holds { who: Binding::Target, .. } => family == Feed,
            Query::MembersBelow { .. } => matches!(family, Birth | Wake),
            Query::Condition { key, at_least: 1 } if key == "world:habitable" => matches!(family, Produce | Exchange | Wake),
            _ => false,
        };
        if !read {
            return Err(format!("{}: its {} requirement has no daily form", p.id, kind(q)));
        }
    }
    Ok(())
}
