#![cfg_attr(not(test), forbid(unsafe_code))]

mod carrying;
mod names;
mod settings;
mod shared;
mod worker;

use std::path::{Path, PathBuf};

use campaign_records::{Campaigns, DOMAIN, VOCABULARY};
use cosmograph_host::world::ReplicationSnapshot;
use domain_store::DomainUse;
use ostiary::declaration::AppDeclaration;

pub use worker::Sharing;
pub use campaign_records::campaign_node;

/// An existing personal shelf already knows its owner. A new address
/// may not silently change which persona the device's campaigns belong to.
pub fn known_owner(settings: &Path) -> Result<Option<String>, String> {
    Ok(settings::Settings::read(settings)?.persona)
}

/// A campaign's file as the application keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub path: PathBuf,
    pub name: String,
    pub away: bool,
}

/// Where the application keeps campaigns, and what only it can do to one.
pub trait Shelf: Send + 'static {
    fn campaigns(&self) -> Vec<Kept>;

    /// Moves a campaign to where one of this name belongs, or with no
    /// campaign to move says where a new one goes. Never over another file.
    fn place(&self, from: Option<&Path>, name: &str, away: bool) -> Result<PathBuf, String>;

    /// Founds a campaign of its own from a world another campaign reached.
    fn found(&self, world: ReplicationSnapshot, name: &str) -> Result<PathBuf, String>;
}

/// One of the places a campaign stands when devices played it apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub digest: String,
    pub device: String,
    pub at_ms: u64,
    pub here: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// This device has everything the others sent, and they have its play.
    Together,
    /// Play on this device has not been sent yet.
    Waiting,
    /// Other devices have played on, and it is not all here yet.
    Arriving,
    /// Devices played on from the same place without each other.
    Apart(Vec<Version>),
}

/// A campaign the person keeps on all their devices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub session: String,
    pub name: String,
    pub away: bool,
    pub file: Option<PathBuf>,
    pub standing: Standing,
    /// Another device that has it open.
    pub open_on: Option<String>,
    pub trouble: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub on: bool,
    pub campaigns: Vec<Shown>,
    pub trouble: Option<String>,
}

pub fn used(app: &'static str, declaration: AppDeclaration) -> DomainUse<Campaigns> {
    DomainUse {
        app,
        declaration,
        domain: DOMAIN,
        title: "Campaigns",
        vocabulary: VOCABULARY,
        rules: Campaigns,
    }
}

fn told(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn now_ms() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |now| u64::try_from(now.as_millis()).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests;
