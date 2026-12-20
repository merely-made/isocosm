use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Query {
    Alive(Binding),
    Trait {
        who: Binding,
        key: Key,
    },
    Account {
        who: Binding,
        key: Key,
        at_least: u64,
    },
    Below {
        who: Binding,
        key: Key,
        amount: u64,
    },
    Age {
        at_least: Tick,
    },
    Condition {
        key: Key,
        at_least: i64,
    },
    Part {
        who: Binding,
        revision: u64,
        part: Id,
    },
    Related {
        kind: Key,
    },
    Mood {
        at_least: i64,
    },
    MoodBelow {
        amount: i64,
    },
    Holds {
        who: Binding,
        at_least: u64,
    },
    HoldsBelow {
        who: Binding,
        amount: u64,
    },
    Wounded {
        who: Binding,
        at_least: u64,
    },
    Members {
        among: BTreeSet<Key>,
        at_least: u64,
    },
    MembersBelow {
        among: BTreeSet<Key>,
        amount: u64,
    },
    MembersPer {
        among: BTreeSet<Key>,
        per: BTreeSet<Key>,
        at_least: u64,
    },
    Expresses {
        function: Key,
    },
    Computed(Expr),
    Routes {
        who: Binding,
        function: Key,
        role: Role,
    },
    Project {
        definition: Key,
        phase: crate::projects::Phase,
        process: Key,
    },
    ProjectDecision,
    InstitutionDecision,
    Institution {
        producer: Key,
    },
    Sensed {
        reading: Key,
        at_least: u64,
    },
    MembersPerHead {
        among: BTreeSet<Key>,
        per: Option<BTreeSet<Key>>,
        at_least: u64,
        per_members: u64,
    },
    EmptyBody,
    FoodPerHead {
        feed: Key,
        at_least: u64,
        per_members: u64,
    },
    EdiblePerHead {
        feed: Key,
        at_least: u64,
        per_members: u64,
    },
    Supplies {
        from: Binding,
        to: Binding,
        carried: crate::process::Carried,
    },
    Trades {
        who: Binding,
        what: crate::process::Trade,
    },
    Takes {
        who: Binding,
        class: crate::process::DeadClass,
    },
    FixingCanopy,
    FixingShare {
        tissue: Key, budget: u32, period: u64,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        projected: bool,
    },
    Pocket { who: Binding, run: u8 },
    PocketVacant,
    SoilContact(crate::ecology::soil::Contact),
    MigrationMotive { amount: i64 },
}
