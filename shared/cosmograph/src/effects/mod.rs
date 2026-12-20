pub mod embodiment;
pub mod functions;
pub mod pack;
pub mod reading;

pub use embodiment::{bearing_parts, embodied, expressed_traits};
pub use pack::{
    Amount, Bearer, DEFAULT_EFFECT, EffectPackTable, MarkForm, MarkRequest, PackRule, Refusal,
};
pub use reading::{GlyphGrantOutcome, Journal};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Glyph {
    Quotes,
    Slashes,
    Backticks,
}

impl Glyph {
    pub const ALL: &'static [Self] = &[Self::Quotes, Self::Slashes, Self::Backticks];

    pub fn label(self) -> &'static str {
        match self {
            Self::Quotes => "quotes",
            Self::Slashes => "slashes",
            Self::Backticks => "backticks",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Quotes => "\"",
            Self::Slashes => "/",
            Self::Backticks => "`",
        }
    }
}

#[cfg(test)]
mod tests;
