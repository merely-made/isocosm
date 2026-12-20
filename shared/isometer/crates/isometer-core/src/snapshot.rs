use serde::{Serialize, de::DeserializeOwned};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecError {
    Encode,
    Decode,
}

pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, CodecError> {
    postcard::to_allocvec(value).map_err(|_| CodecError::Encode)
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, CodecError> {
    postcard::from_bytes(bytes).map_err(|_| CodecError::Decode)
}

pub use state_witness::hash_bytes;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_witness_keeps_its_values() {
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(hash_bytes(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hash_bytes(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(hash_bytes(b"isocosm"), 0xa005_dbe9_febc_5e04);
        assert_eq!(hash_bytes(&all), 0x4242_dc52_49c3_3625);
    }
    use crate::body::{BodyDocument, VolumeRef};

    #[test]
    fn a_body_round_trips_through_the_seam() {
        let body = BodyDocument::new(VolumeRef::from_tag(1), [2, 2, 2]);
        let bytes = encode(&body).unwrap();
        assert_eq!(decode::<BodyDocument>(&bytes).unwrap(), body);
    }

    #[test]
    fn the_witness_separates_different_bytes() {
        assert_eq!(hash_bytes(b"abc"), hash_bytes(b"abc"));
        assert_ne!(hash_bytes(b"abc"), hash_bytes(b"abd"));
    }

    #[test]
    fn a_short_buffer_is_refused_rather_than_guessed() {
        assert_eq!(decode::<BodyDocument>(&[]), Err(CodecError::Decode));
    }
}
