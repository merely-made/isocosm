use serde::{Deserialize, Serialize};

pub const STORY_VALUE: &str = "Story";
pub const ENTRY_VALUE: &str = "Entry";

pub const SAY: &str = "vtt.story-say";
pub const WRITE: &str = "vtt.story-write";
pub const REMOVE: &str = "vtt.story-remove";
pub const REVEAL: &str = "vtt.story-reveal";
pub const LINK: &str = "vtt.story-link";
pub const PIN: &str = "vtt.story-pin";
pub const RENAME: &str = "vtt.story-rename";

pub const SPOKEN_LIMIT: usize = 2000;
pub const NAME_LIMIT: usize = 64;
pub const TEXT_LIMIT: usize = 4000;
pub const TAG_LIMIT: usize = 8;
pub const WORDS_LIMIT: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryKind {
    #[default]
    Person,
    Place,
    Group,
    Event,
    Note,
}

impl EntryKind {
    pub const ALL: [EntryKind; 5] = [
        Self::Person,
        Self::Place,
        Self::Group,
        Self::Event,
        Self::Note,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Person => "Person",
            Self::Place => "Place",
            Self::Group => "Group",
            Self::Event => "Event",
            Self::Note => "Note",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reach {
    #[default]
    Everyone,
    Gm,
    Author,
}

impl Reach {
    pub const ALL: [Reach; 3] = [Self::Everyone, Self::Gm, Self::Author];

    pub fn label(self) -> &'static str {
        match self {
            Self::Everyone => "Everyone",
            Self::Gm => "GM",
            Self::Author => "Only me",
        }
    }

    pub fn admits(self, me: u64, gm: bool, author: u64) -> bool {
        match self {
            Self::Everyone => true,
            Self::Gm => gm || me == author,
            Self::Author => me == author,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub site: u64,
    pub at: [i64; 2],
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<u64>,
    #[serde(default)]
    pub narrate: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to: Vec<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Write {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    pub kind: EntryKind,
    pub name: String,
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default)]
    pub reach: Reach,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub id: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub from: u64,
    pub to: u64,
    pub words: String,
    #[serde(default)]
    pub reach: Reach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pinning {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<Pin>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rename {
    pub body: u64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RolledDice {
    pub expr: String,
    pub dice: Vec<u16>,
    pub total: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TalkLine {
    pub id: u64,
    pub who: String,
    pub text: String,
    #[serde(default)]
    pub narration: bool,
    #[serde(default)]
    pub mine: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<RolledDice>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Companion {
    pub participant: u64,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastMember {
    pub body: u64,
    pub name: String,
    pub speaks: bool,
    #[serde(default)]
    pub renames: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryView {
    pub gm: bool,
    pub acting: bool,
    pub talk: Vec<TalkLine>,
    #[serde(default)]
    pub folded: u64,
    #[serde(default)]
    pub companions: Vec<Companion>,
    #[serde(default)]
    pub cast: Vec<CastMember>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tie {
    pub id: u64,
    pub other: u64,
    pub name: String,
    pub words: String,
    pub outward: bool,
    pub reach: Reach,
    pub editable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryView {
    pub id: u64,
    pub kind: EntryKind,
    pub name: String,
    pub text: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub reach: Reach,
    pub author: String,
    pub editable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<Pin>,
    #[serde(default)]
    pub ties: Vec<Tie>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reach_keeps_secrets_between_the_right_people() {
        assert!(Reach::Everyone.admits(2, false, 1));
        assert!(Reach::Gm.admits(9, true, 1));
        assert!(Reach::Gm.admits(1, false, 1));
        assert!(!Reach::Gm.admits(2, false, 1));
        assert!(!Reach::Author.admits(9, true, 1));
        assert!(Reach::Author.admits(1, false, 1));
    }
}
