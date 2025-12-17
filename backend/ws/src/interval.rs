use serde::{Deserialize, Serialize};
use strum_macros::EnumIter;

#[derive(Debug, Hash, Eq, PartialEq, Deserialize, Serialize, EnumIter)]
pub enum TickInterval {
    #[serde(rename = "1m")]
    OneM,
    #[serde(rename = "5m")]
    FiveM,
    #[serde(rename = "15m")]
    FifteenM,
}

impl TickInterval {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "1m" => Some(TickInterval::OneM),
            "5m" => Some(TickInterval::FiveM),
            "15m" => Some(TickInterval::FifteenM),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            TickInterval::OneM => "1m",
            TickInterval::FiveM => "5m",
            TickInterval::FifteenM => "15m",
        }
    }
}
