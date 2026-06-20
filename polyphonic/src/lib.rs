mod error;
mod source;
pub mod sources;
mod track;

pub use error::Error;
pub use source::Source;
pub use track::{SourceId, Track};

use futures::future::join_all;

pub struct Hub {
    sources: Vec<Box<dyn Source>>,
}

impl Hub {
    pub fn new(sources: Vec<Box<dyn Source>>) -> Self {
        Self { sources }
    }

    pub async fn search(&self, query: &str) -> Vec<Track> {
        join_all(self.sources.iter().map(|s| s.search(query)))
            .await
            .into_iter()
            .zip(self.sources.iter())
            .flat_map(|(result, source)| match result {
                Ok(tracks) => tracks,
                Err(e) => {
                    eprintln!("[{}] {e}", source.name());
                    vec![]
                }
            })
            .collect()
    }
}
