use crate::state::{today, Desk, Reply};
use std::sync::Arc;
use std::time::Duration;
use strevo_core::leetcode::{
    level_query, read_level, read_solves, solves_query, ADDRESS, MOST_REPLY_BYTES,
};
use strevo_core::Moment;
use tauri::{AppHandle, Manager};
use ureq::tls::TlsConfig;
use ureq::Agent;

const LONGEST: Duration = Duration::from_secs(20);

pub fn check(a: &AppHandle, is_asked: bool) -> bool {
    let k = a.state::<Desk>();
    let Ok(Some(n)) = find_name(&k, is_asked) else {
        return false;
    };
    let g = build_agent();
    let l = match ask(&k, &g, &solves_query(&n)) {
        Some(b) => read_solves(&b),
        None => None,
    };
    let Ok(level_of) = keep_solves(&k, &n, l) else {
        return false;
    };
    if let Some(x) = level_of {
        if let Some(b) = ask(&k, &g, &level_query(&x)) {
            let _ = keep_level(&k, &x, &b);
        }
    }
    true
}

fn find_name(k: &Desk, is_asked: bool) -> Reply<Option<String>> {
    let mut o = k.open()?;
    k.check(o.store()?.leetcode_to_check(Moment::now(), is_asked))
}

fn keep_solves(
    k: &Desk,
    n: &str,
    l: Option<Vec<strevo_core::leetcode::Solve>>,
) -> Reply<Option<String>> {
    let mut o = k.open()?;
    let r = o.store()?.take_solves(today(), Moment::now(), n, l);
    Ok(k.check(r)?.level_of)
}

fn keep_level(k: &Desk, slug: &str, b: &[u8]) -> Reply<()> {
    let Some(x) = read_level(b) else {
        return Ok(());
    };
    let mut o = k.open()?;
    k.check(o.store()?.take_level(slug, x))
}

#[allow(deprecated)]
fn build_agent() -> Agent {
    let p = Arc::new(rustls::crypto::ring::default_provider());
    let t = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(p)
        .build();
    Agent::config_builder()
        .timeout_global(Some(LONGEST))
        .max_redirects(0)
        .https_only(true)
        .tls_config(t)
        .build()
        .into()
}

fn ask(k: &Desk, g: &Agent, q: &str) -> Option<Vec<u8>> {
    match send(g, q) {
        Ok(b) => Some(b),
        Err(e) => {
            k.note(&format!("leetcode {e}"));
            None
        }
    }
}

fn send(g: &Agent, q: &str) -> Result<Vec<u8>, ureq::Error> {
    let mut r = g
        .post(ADDRESS)
        .header("Content-Type", "application/json")
        .header("Referer", "https://leetcode.com")
        .send(q)?;
    r.body_mut()
        .with_config()
        .limit(MOST_REPLY_BYTES as u64)
        .read_to_vec()
}
