use crate::{Error, Track};
use async_trait::async_trait;

#[async_trait]
pub trait Source: Send + Sync {
    fn name(&self) -> &str;
    async fn search(&self, query: &str) -> Result<Vec<Track>, Error>;
    async fn stream_url(&self, track: &Track) -> Result<String, Error>;
}
