use async_trait::async_trait;
use rand::{self, RngExt};

use crate::{Error, Source, SourceId, Track};

pub struct Subsonic {
    client: reqwest::Client,
    url: String,
    user: String,
    // TODO: SECURITY
    pass: String,
}

// https://subsonic.org/pages/api.jsp
impl Subsonic {
    // Subsonic auth: random salt + md5(password + salt)
    fn auth_params(&self) -> Vec<(&str, String)> {
        let salt: String = rand::rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(10)
            .map(char::from)
            .collect();
        let token = format!("{:x}", md5::compute(format!("{}{}", self.pass, salt)));
        vec![
            ("u", self.user.clone()),
            ("t", token),
            ("s", salt),
            ("v", "1.16.1".into()),
            ("c", "polyphonic".into()),
            ("f", "json".into()),
        ]
    }

    pub fn new(url: impl Into<String>, user: impl Into<String>, pass: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            url: url.into(),
            user: user.into(),
            pass: pass.into(),
        }
    }
}

#[async_trait]
impl Source for Subsonic {
    fn name(&self) -> &str {
        "subsonic"
    }

    async fn search(&self, query: &str) -> Result<Vec<Track>, Error> {
        // Takes the base URL string stored in the struct and pases it into a Url object
        // map_err converts a parse error into a Source error
        let mut url = reqwest::Url::parse(&self.url).map_err(|e| Error::Source(e.to_string()))?;

        // Adds a path at the end of the URL (e.g "https://example.com/rest/stream")
        // look at https://subsonic.org/pages/api.jsp#search3
        url.set_path("/rest/search3");

        // get a mutable handle to the url query string so we can add parameters to it
        url.query_pairs_mut()
            .append_pair("query", query)
            .extend_pairs(self.auth_params());

        // make the request
        let response = self
            .client
            .get(url)
            .send()
            .await?
            .json::<serde_json::Value>()
            .await?;

        // parse response into a Vec<Track>
        let songs = response["subsonic-response"]["searchResult3"]["song"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        Ok(songs
            .into_iter()
            .filter_map(|s| {
                let id = s["id"].as_str()?.to_string();
                let title = s["title"].as_str()?.to_string();
                let artist = s["artist"].as_str()?.to_string();
                let album = s["album"].as_str()?.to_string();
                let duration_ms = s["duration"].as_u64().unwrap_or(0) * 1000;

                Some(Track {
                    id: format!("Subsonic:{}", id),
                    native_id: id,
                    source: SourceId::Subsonic,
                    title,
                    artist,
                    album,
                    duration_ms,
                })
            })
            .collect())
    }

    /// Returns a URL that can be used to play/stream the audio for a given track
    ///
    /// # Errors
    ///
    /// This function will return an error if the base URL is invalid
    /// `rust
    /// let mut url = reqwest::Url::parse(&self.url).map_err(|e| Error::Source(e.to_string()))?;
    /// `
    async fn stream_url(&self, track: &Track) -> Result<String, Error> {
        // Takes the base URL string stored in the struct and pases it into a Url object
        // map_err converts a parse error into a Source error
        let mut url = reqwest::Url::parse(&self.url).map_err(|e| Error::Source(e.to_string()))?;

        // Adds a path at the end of the URL (e.g "https://example.com/rest/stream")
        // look at https://subsonic.org/pages/api.jsp#stream
        url.set_path("/rest/stream");

        // get a mutable handle to the url query string so we can add parameters to it
        url.query_pairs_mut()
            // track.id tells subsonic which track to stream
            .append_pair("id", &track.id)
            // append all the auth parameters to the query string
            .extend_pairs(self.auth_params());

        // the url at this point should look something like
        // https://example.com/rest/stream?id=abc123&u=guest&t=<token>&s=<salt>&v=1.16.1&c=polyphonic&f=json

        Ok(url.to_string())
    }
}
