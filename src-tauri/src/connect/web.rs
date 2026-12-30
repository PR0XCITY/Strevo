use std::sync::Arc;
use std::time::Duration;
use ureq::tls::TlsConfig;
use ureq::Agent;

const LONGEST: Duration = Duration::from_secs(20);

#[allow(deprecated)]
pub fn build_agent(https_only: bool) -> Agent {
    let p = Arc::new(rustls::crypto::ring::default_provider());
    let t = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(p)
        .build();
    Agent::config_builder()
        .timeout_global(Some(LONGEST))
        .max_redirects(0)
        .https_only(https_only)
        .tls_config(t)
        .build()
        .into()
}
