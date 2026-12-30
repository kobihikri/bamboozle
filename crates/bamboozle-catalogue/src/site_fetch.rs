//! One address fetched whole, under a time limit and a size limit, or the
//! plain reason it was not: the site refused, it took too long, it sent
//! too much, or it could not be reached. A site that points elsewhere is
//! not followed there; its answer counts as a refusal.

use std::time::Duration;
use ureq::{Agent, Error};

use crate::site::SECURE;

/// How each failure reads, after the address that was asked for.
const REFUSED: &str = "was refused by the site, which answered";
const TOO_SLOW: &str = "was given up on at the time limit of";
const TOO_LARGE: &str = "was given up on at the size limit of";
const UNREACHABLE: &str = "is unreachable";

/// The bytes at an address, taken within `(patience, limit)`: no longer
/// than the one and no more bytes than the other.
pub(crate) fn fetched(address: &str, limits: (Duration, u64)) -> Result<Vec<u8>, String> {
    let (patience, limit) = limits;
    let config = Agent::config_builder()
        .timeout_global(Some(patience))
        .https_only(address.starts_with(SECURE))
        .max_redirects(u32::MIN)
        .build();
    let agent: Agent = config.into();
    let read = agent.get(address).call().and_then(|mut response| {
        let status = response.status();
        let elsewhere = (!status.is_success()).then(|| Error::StatusCode(status.as_u16()));
        let body = response.body_mut().with_config().limit(limit);
        elsewhere.map_or_else(|| body.read_to_vec(), Err)
    });
    read.map_err(|error| why(&error, limits))
}

/// Why a fetch failed, naming the limit when a limit ended it.
fn why(error: &Error, limits: (Duration, u64)) -> String {
    let (patience, limit) = limits;
    match error {
        Error::StatusCode(status) => format!("{REFUSED} {status}"),
        Error::Timeout(_) => format!("{TOO_SLOW} {} ms", patience.as_millis()),
        Error::BodyExceedsLimit(_) => format!("{TOO_LARGE} {limit} bytes"),
        other => format!("{UNREACHABLE}: {other}"),
    }
}
