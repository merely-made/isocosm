use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Entropy, Policy, Proposal, Refused, Request, Runner};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub name: String,
    pub seed: u64,
    pub request: Request,
    pub expected: Proposal,
    pub draws: Vec<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mismatch {
    Refused(Refused),
    Proposal { found: Proposal },
    Draws { found: Vec<u64> },
}

impl Fixture {
    pub fn read(path: &Path) -> Result<Self, String> {
        crate::data::read(path).map_err(|error| {
            let why = match error {
                crate::data::ReadError::Unreadable(why)
                | crate::data::ReadError::Malformed(why) => why,
            };
            format!("{}: {why}", path.display())
        })
    }

    pub fn check(&self, script: &str, policy: Policy) -> Result<(), Mismatch> {
        let mut runner = Runner::load(script, policy).map_err(Mismatch::Refused)?;
        let entropy = Entropy::from_seed(self.seed);
        let found = runner
            .propose(&self.request, &entropy)
            .map_err(Mismatch::Refused)?;
        if found != self.expected {
            return Err(Mismatch::Proposal { found });
        }
        if entropy.draws != self.draws {
            return Err(Mismatch::Draws {
                found: entropy.draws,
            });
        }
        Ok(())
    }

    pub fn request(&self) -> &Request {
        &self.request
    }
}
