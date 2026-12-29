use serde::Serialize;

/// A newer version of Forgaya.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateMessage {
    pub version: String,
}

/// How much of it is here, in bytes. Not every server says how much there is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct UpdateProgressMessage {
    pub done: u64,
    pub total: Option<u64>,
}
