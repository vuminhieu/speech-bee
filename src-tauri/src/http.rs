//! HTTP clients.

use reqwest::{Client, ClientBuilder};
use std::time::Duration;

/// Every client starts here: building one fails until a TLS provider is chosen for the process.
#[allow(deprecated)] // ring, like the updater plugin: the suggested provider needs more build tools.
pub fn client() -> ClientBuilder {
    // An error only means that one is chosen already.
    let _ = rustls::crypto::ring::default_provider().install_default();
    Client::builder()
}

/// For large files: no limit on the whole time, only on the time without anything arriving.
pub fn for_downloads() -> Result<Client, String> {
    let client = client().connect_timeout(Duration::from_secs(20)).read_timeout(Duration::from_secs(60)).user_agent("speech-bee");
    client.build().map_err(|e| e.to_string())
}
