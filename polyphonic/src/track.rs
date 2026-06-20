use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceId {
    Subsonic,
    Spotify,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub native_id: String,
    pub source: SourceId,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u64,
}
