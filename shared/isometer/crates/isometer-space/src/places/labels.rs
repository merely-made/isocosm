use super::{BTreeMap, PlaceId};
use serde::{Deserializer, Serializer, de::{self, MapAccess, Visitor}, ser::SerializeMap};

pub(super) type Index = BTreeMap<[i64; 3], (i64, PlaceId)>;

pub(super) fn insert(index: &mut Index, [x, z, y]: [i64; 3], id: PlaceId) {
    let mut hi = y;
    if let Some(next) = y.checked_add(1) {
        let key = [x, z, next];
        if let Some(&(end, _)) = index.get(&key).filter(|&&(_, above)| above == id) {
            hi = end;
            index.remove(&key);
        }
    }
    if let Some((_, (last, below))) = index.range_mut([x, z, i64::MIN]..[x, z, y]).next_back()
        && *below == id && last.checked_add(1) == Some(y)
    {
        *last = hi;
        return;
    }
    index.insert([x, z, y], (hi, id));
}

pub(super) fn serialize<S: Serializer>(index: &Index, serializer: S) -> Result<S::Ok, S::Error> {
    let count = index.iter().try_fold(0usize, |n, (at, (end, _))| {
        n.checked_add(usize::try_from(end.abs_diff(at[2])).ok()?)?.checked_add(1)
    }).ok_or_else(|| serde::ser::Error::custom("too many place labels"))?;
    let mut map = serializer.serialize_map(Some(count))?;
    for (&[x, z, start], &(end, id)) in index {
        for y in start..=end {
            map.serialize_entry(&[x, z, y], &id)?;
        }
    }
    map.end()
}

pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Index, D::Error> {
    struct Labels;
    impl<'de> Visitor<'de> for Labels {
        type Value = Index;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a map of cells to places")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Index, M::Error> {
            let mut index = Index::new();
            while let Some(([x, z, y], id)) = map.next_entry::<[i64; 3], PlaceId>()? {
                if index.range([x, z, i64::MIN]..=[x, z, y]).next_back().is_some_and(|(_, (end, _))| y <= *end) {
                    return Err(de::Error::custom("duplicate place label"));
                }
                insert(&mut index, [x, z, y], id);
            }
            Ok(index)
        }
    }
    deserializer.deserialize_map(Labels)
}
