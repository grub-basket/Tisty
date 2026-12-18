use serde::{Deserialize, Serialize};

use crate::event::DeviceId;

pub type DraftId = ulid::Ulid;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<DraftMade>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settles: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taken: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftMade {
    pub kind: String,
    pub name: String,
    pub whom: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assistant: Option<String>,
    pub computer: DeviceId,
    pub files: Vec<DraftFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hook: Option<DraftHook>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftFile {
    pub path: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftHook {
    pub event: String,
    pub tools: String,
    pub timeout: u32,
    pub agents: Vec<String>,
}
