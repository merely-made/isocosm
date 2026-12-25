use serde::{Deserialize, Serialize};
pub use wing_formats::{Chronicle, Deed, PartOrigin};

use cosmograph::asserted::{Character, HistoryLine};

pub const CHRONICLE_SCHEMA: &str = wing_formats::CHRONICLE_SCHEMA;

pub const VESSEL: &str = wing_formats::VTT_VESSEL;

pub const LOST_PART: &str = "lost-part";

const MAGIC: [u8; 8] = wing_formats::CHRONICLE_MAGIC;
const VERSION: u16 = wing_formats::CHRONICLE_VERSION;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChronicleError {
    TooShort {
        got: usize,
    },
    WrongSchema,
    UnknownVersion {
        found: u16,
        expected: u16,
    },
    Malformed,
    Inconsistent,
}

fn chronicle_error(error: wing_formats::WireError) -> ChronicleError {
    match error {
        wing_formats::WireError::TooShort { got } => ChronicleError::TooShort { got },
        wing_formats::WireError::WrongSchema { .. } => ChronicleError::WrongSchema,
        wing_formats::WireError::UnknownVersion { found, expected } => {
            ChronicleError::UnknownVersion { found, expected }
        },
        wing_formats::WireError::Malformed | wing_formats::WireError::Encode => {
            ChronicleError::Malformed
        },
        wing_formats::WireError::Inconsistent => ChronicleError::Inconsistent,
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct HistoryDetail {
    id: String,
    text: String,
    #[serde(default)]
    participants: Vec<String>,
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrival {
    chronicle: Chronicle,
}

impl Arrival {
    pub fn read(bytes: &[u8]) -> Result<Self, ChronicleError> {
        let chronicle = wing_formats::read_chronicle(bytes).map_err(chronicle_error)?;
        wing_formats::validate_chronicle(&chronicle).map_err(|_| ChronicleError::Inconsistent)?;
        Ok(Self { chronicle })
    }

    pub fn founded(chronicle: Chronicle) -> Result<Self, ChronicleError> {
        wing_formats::validate_chronicle(&chronicle).map_err(|_| ChronicleError::Inconsistent)?;
        Ok(Self { chronicle })
    }

    pub fn chronicle(&self) -> &Chronicle {
        &self.chronicle
    }

    pub fn species(&self) -> u32 {
        self.chronicle.species
    }

    pub fn incorporated_parts(&self) -> usize {
        self.chronicle
            .parts
            .iter()
            .filter(|part| part.is_incorporated())
            .count()
    }

    pub fn character(&self, id: impl Into<String>, name: impl Into<String>) -> Character {
        Character {
            key: id.into(),
            name: name.into(),
            tags: Default::default(),
            faction: None,
            place: None,
            table: None,
        }
    }

    pub fn record(&mut self, event: &HistoryLine) {
        let detail = HistoryDetail {
            id: event.key.clone(),
            text: event.text.clone(),
            participants: event.participants.clone(),
            place: event.place.clone(),
            tags: event.tags.iter().cloned().collect(),
        };
        self.chronicle.deeds.push(Deed {
            vessel: VESSEL.to_string(),
            verb: event.kind.clone(),
            at: event.time,
            detail: serde_json::to_vec(&detail).unwrap_or_default(),
        });
    }

    pub fn record_loss(&mut self, part: u32, at: i64) {
        self.chronicle.deeds.push(Deed {
            vessel: VESSEL.to_string(),
            verb: LOST_PART.to_string(),
            at,
            detail: part.to_le_bytes().to_vec(),
        });
    }

    pub fn history(&self) -> Vec<HistoryLine> {
        self.chronicle
            .deeds
            .iter()
            .filter(|deed| deed.vessel == VESSEL)
            .filter_map(|deed| {
                let detail: HistoryDetail = serde_json::from_slice(&deed.detail).ok()?;
                Some(HistoryLine {
                    key: detail.id,
                    time: deed.at,
                    kind: deed.verb.clone(),
                    text: detail.text,
                    participants: detail.participants,
                    place: detail.place,
                    tags: detail.tags.into_iter().collect(),
                })
            })
            .collect()
    }

    pub fn foreign(&self) -> impl Iterator<Item = &Deed> {
        self.chronicle
            .deeds
            .iter()
            .filter(|deed| deed.vessel != VESSEL)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, ChronicleError> {
        wing_formats::frame(MAGIC, VERSION, &self.chronicle).map_err(chronicle_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn framed(chronicle: &Chronicle) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend_from_slice(&VERSION.to_le_bytes());
        bytes.extend_from_slice(&postcard::to_allocvec(chronicle).unwrap());
        bytes
    }

    fn creature() -> Vec<u8> {
        framed(&Chronicle {
            species: 7,
            parts: vec![
                PartOrigin::default(),
                PartOrigin {
                    from_species: Some(42),
                    from_part: Some(1),
                    epoch: 3,
                },
            ],
            deeds: vec![Deed {
                vessel: "mesocosm".into(),
                verb: "outlived-its-kind".into(),
                at: 9,
                detail: vec![7, 7, 7],
            }],
        })
    }

    fn event(id: &str, kind: &str, time: i64) -> HistoryLine {
        HistoryLine {
            key: id.into(),
            time,
            kind: kind.into(),
            text: "held the ford through the winter".into(),
            participants: vec!["the-vale".into()],
            place: Some("the-ford".into()),
            tags: ["siege".into()].into(),
        }
    }

    #[test]
    fn a_creature_arrives_into_an_ordinary_roster_slot() {
        let arrival = Arrival::read(&creature()).unwrap();
        let character = arrival.character("mire-01", "Mire");

        assert_eq!(character.key, "mire-01");
        assert_eq!(character.name, "Mire");
        assert_eq!(character.faction, None, "arriving does not join anything");
        assert_eq!(arrival.incorporated_parts(), 1);
    }

    #[test]
    fn this_campaign_appends_history_in_its_own_words() {
        let mut arrival = Arrival::read(&creature()).unwrap();
        arrival.record(&event("h1", "held-the-ford", 40));

        let back = Arrival::read(&arrival.to_bytes().unwrap()).unwrap();
        let history = back.history();

        assert_eq!(history.len(), 1);
        assert_eq!(
            history[0],
            event("h1", "held-the-ford", 40),
            "our own event round-trips whole"
        );
    }

    #[test]
    fn a_date_before_the_founding_survives_the_chronicle() {
        let mut arrival = Arrival::read(&creature()).unwrap();
        arrival.record(&event("born", "birth", -13_149_000));
        let back = Arrival::read(&arrival.to_bytes().unwrap()).unwrap();
        assert_eq!(back.history(), vec![event("born", "birth", -13_149_000)]);
    }

    #[test]
    fn another_games_deeds_are_carried_untouched() {
        let mut arrival = Arrival::read(&creature()).unwrap();
        arrival.record(&event("h1", "held-the-ford", 40));

        let back = Arrival::read(&arrival.to_bytes().unwrap()).unwrap();
        let foreign: Vec<_> = back.foreign().collect();

        assert_eq!(foreign.len(), 1);
        assert_eq!(foreign[0].vessel, "mesocosm");
        assert_eq!(foreign[0].verb, "outlived-its-kind");
        assert_eq!(foreign[0].detail, vec![7, 7, 7]);
        assert_eq!(
            back.history().len(),
            1,
            "and ours is not confused with theirs"
        );
    }

    #[test]
    fn recording_never_removes_anything() {
        let mut arrival = Arrival::read(&creature()).unwrap();
        let before = arrival.chronicle().deeds.len();
        for n in 0..5 {
            arrival.record(&event(&format!("h{n}"), "wintered", 40 + n));
        }
        assert_eq!(arrival.chronicle().deeds.len(), before + 5);
        assert_eq!(
            arrival.foreign().count(),
            1,
            "the foreign deed survived all of it"
        );
    }

    #[test]
    fn a_body_profile_is_not_a_chronicle() {
        let mut profile = b"MESOBODY".to_vec();
        profile.extend_from_slice(&0u16.to_le_bytes());
        profile.extend_from_slice(&[0; 8]);
        assert_eq!(Arrival::read(&profile), Err(ChronicleError::WrongSchema));
    }

    #[test]
    fn a_newer_writer_is_diagnosed() {
        let mut bytes = creature();
        bytes[8..10].copy_from_slice(&4u16.to_le_bytes());
        assert_eq!(
            Arrival::read(&bytes),
            Err(ChronicleError::UnknownVersion {
                found: 4,
                expected: VERSION
            })
        );
    }

    #[test]
    fn a_v0_record_with_our_old_vessel_reads_as_ours() {
        let mut chronicle = Chronicle::default();
        chronicle.parts.push(PartOrigin::default());
        chronicle.deeds.push(Deed {
            vessel: wing_formats::V0_VTT_VESSEL.into(),
            verb: "held-the-ford".into(),
            at: 5,
            detail: br#"{"id":"h","text":"held"}"#.to_vec(),
        });
        let v0 = wing_formats::frame(MAGIC, 0, &chronicle).unwrap();
        let arrival = Arrival::read(&v0).unwrap();
        assert_eq!(arrival.history().len(), 1);
        assert_eq!(arrival.foreign().count(), 0);
        assert_eq!(wing_formats::peek(MAGIC, &arrival.to_bytes().unwrap()), Ok(VERSION));
    }

    #[test]
    fn a_partless_record_is_refused() {
        let bytes = framed(&Chronicle {
            species: 1,
            parts: vec![],
            deeds: vec![],
        });
        assert_eq!(Arrival::read(&bytes), Err(ChronicleError::Inconsistent));
        assert_eq!(
            Arrival::read(b"MESO"),
            Err(ChronicleError::TooShort { got: 4 })
        );
    }
}
