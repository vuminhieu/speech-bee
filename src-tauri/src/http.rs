//! HTTP clients.

use reqwest::{Client, ClientBuilder};

/// Every client starts here: building one fails until a TLS provider is chosen for the process.
#[allow(deprecated)] // ring, like the updater plugin: the suggested provider needs more build tools.
pub fn client() -> ClientBuilder {
    // An error only means that one is chosen already.
    let _ = rustls::crypto::ring::default_provider().install_default();
    Client::builder()
}
