use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summa {
    pub subject: String,
    pub level: u32,
    pub quality: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Study {
    pub copy: ItemId,
    pub until: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SavedLibrary")]
pub struct Covenant {
    pub library: BTreeMap<ItemId, Summa>,
    pub studies: BTreeMap<TokenId, Study>,
    next_copy: usize,
    #[serde(skip_serializing_if = "Charter::is_empty")]
    pub charter: Charter,
}

pub(super) fn copy_id(index: usize) -> ItemId {
    ItemId::new(format!("ars5:summa:{index}"))
}

impl Covenant {
    pub(super) fn add(&mut self, book: Summa) -> Result<(), String> {
        let id = copy_id(self.next_copy);
        if self.library.contains_key(&id) {
            return Err("summa copy ID already issued".into());
        }
        self.next_copy = self
            .next_copy
            .checked_add(1)
            .ok_or("summa copy IDs exhausted")?;
        self.library.insert(id, book);
        Ok(())
    }

    pub(super) fn validate(&self, r: &records::Records) -> Result<(), String> {
        let mut bound = std::collections::BTreeSet::new();
        for (id, book) in &self.library {
            if let Some(item) = &book.item
                && (item.0.trim().is_empty() || !bound.insert(item))
            {
                return Err(format!("invalid or repeated physical summa {}", item.0));
            }
            if book.level == 0
                || book.quality == 0
                || (r.ability(&book.subject).is_none() && r.art(&book.subject).is_none())
            {
                return Err(format!("invalid summa {:?}", id.0));
            }
        }
        if self
            .studies
            .values()
            .any(|s| !self.library.contains_key(&s.copy))
        {
            return Err("study refers to a missing summa copy".into());
        }
        self.charter.validate(r)?;
        Ok(())
    }
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SavedLibrary {
    library: Option<Books>,
    studies: BTreeMap<TokenId, SavedStudy>,
    next_copy: Option<usize>,
    charter: Charter,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Books {
    ById(BTreeMap<ItemId, Summa>),
    ByIndex(Vec<Summa>),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedStudy {
    ById(Study),
    ByIndex(IndexedStudy),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IndexedStudy {
    summa: usize,
    until: u64,
}

impl TryFrom<SavedLibrary> for Covenant {
    type Error = String;

    fn try_from(saved: SavedLibrary) -> Result<Self, String> {
        let legacy = saved.next_copy.is_none();
        let mut result = Self { charter: saved.charter, ..Self::default() };
        match (saved.library, saved.next_copy) {
            (Some(Books::ById(books)), Some(next)) => {
                for key in books.keys() {
                    if let Some(index) = key.0.strip_prefix("ars5:summa:") {
                        if !index.parse::<usize>().is_ok_and(|n| n < next) {
                            return Err(format!("invalid summa copy sequence for {}", key.0));
                        }
                    }
                }
                result.library = books;
                result.next_copy = next;
            },
            (Some(Books::ByIndex(books)), None) => {
                for book in books {
                    result.add(book)?;
                }
            },
            (None, None) => {},
            _ => return Err("inconsistent library format or missing copy sequence".into()),
        }
        for (actor, saved) in saved.studies {
            let study = match saved {
                SavedStudy::ByIndex(old) if legacy => Study {
                    copy: copy_id(old.summa),
                    until: old.until,
                },
                SavedStudy::ById(study) if !legacy => study,
                _ => return Err("study and library use different copy identities".into()),
            };
            if !result.library.contains_key(&study.copy) {
                return Err(format!("study refers to unknown book {}", study.copy.0));
            }
            result.studies.insert(actor, study);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_study_follows_the_same_copy_after_a_roundtrip_and_reordering() {
        let saved = r#"{"library":[{"subject":"corpus","level":4,"quality":2},{"subject":"animal","level":8,"quality":7}],"studies":{"12":{"summa":1,"until":400}}}"#;
        let mut covenant: Covenant = serde_json::from_str(saved).unwrap();
        let id = TokenId(12);
        let copy = covenant.studies[&id].copy.clone();
        assert_eq!(covenant.library[&copy].subject, "animal");
        covenant.library.remove(&copy_id(0));
        covenant
            .add(Summa {
                subject: "rego".into(),
                level: 2,
                quality: 4,
                item: None,
            })
            .unwrap();
        let reopened: Covenant =
            serde_json::from_slice(&serde_json::to_vec(&covenant).unwrap()).unwrap();
        assert_eq!(reopened.studies[&id].copy, copy);
        assert_eq!(reopened.library[&copy].quality, 7);
        assert!(
            serde_json::from_str::<Covenant>(&saved.replace("\"summa\":1", "\"summa\":2")).is_err()
        );
    }
}
