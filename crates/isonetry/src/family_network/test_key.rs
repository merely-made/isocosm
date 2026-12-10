//! An in-process record key for tests: p2panda's key for building and
//! verifying by hand, and the same seed's keypair as a [`WriterKey`].

use murm_replication::{SigningRefusal, Writer, WriterKey};
use p2panda_core::SigningKey;
use personae::Ed25519Keypair;

pub(crate) struct TestKey {
    key: SigningKey,
    pair: Ed25519Keypair,
}

impl TestKey {
    pub(crate) fn from_seed(seed: [u8; 32]) -> Self {
        Self { key: SigningKey::from_bytes(&seed), pair: Ed25519Keypair::from_seed(seed) }
    }

    /// The key as a lane writer.
    pub(crate) fn writer(&self) -> Writer {
        Writer::in_process(&self.pair)
    }
}

impl std::ops::Deref for TestKey {
    type Target = SigningKey;
    fn deref(&self) -> &SigningKey {
        &self.key
    }
}

impl WriterKey for TestKey {
    fn public_key(&self) -> [u8; 32] {
        WriterKey::public_key(&self.pair)
    }

    fn sign(&self, bytes: &[u8]) -> Result<[u8; 64], SigningRefusal> {
        WriterKey::sign(&self.pair, bytes)
    }
}
