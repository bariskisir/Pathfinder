//! Bounded HTTP helpers shared by GitHub and GitLab review backends.

use crate::error::{ReviewError, ReviewResult};
use pathfinder_core::APP_VERSION;
use serde::de::DeserializeOwned;
use std::fmt::Write as _;
use std::time::Duration;

const DEFAULT_TIMEOUT_SECS: u64 = 30;
const MAX_RESPONSE_BYTES: u64 = 8 * 1024 * 1024;

pub(crate) fn make_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(DEFAULT_TIMEOUT_SECS)))
        .http_status_as_error(false)
        .build()
        .into()
}

pub(crate) fn user_agent() -> String {
    format!("Pathfinder/{APP_VERSION}")
}

pub(crate) fn redact_secret(input: &str, token: &str) -> String {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        input.to_string()
    } else {
        input.replace(trimmed, "<REDACTED>")
    }
}

pub(crate) fn read_json_response<T: DeserializeOwned>(
    mut resp: ureq::http::Response<ureq::Body>,
    token: &str,
) -> ReviewResult<T> {
    let status = resp.status().as_u16();
    let text = resp
        .body_mut()
        .with_config()
        .limit(MAX_RESPONSE_BYTES)
        .read_to_string()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;

    if status == 401 || status == 403 {
        let msg = extract_api_message(&text);
        return Err(ReviewError::Unauthorized(redact_secret(&msg, token)));
    }
    if !(200..300).contains(&status) {
        let msg = extract_api_message(&text);
        return Err(ReviewError::HttpStatus {
            status,
            message: redact_secret(&msg, token),
        });
    }

    serde_json::from_str(&text)
        .map_err(|e| ReviewError::Parse(redact_secret(&e.to_string(), token)))
}

fn extract_api_message(body: &str) -> String {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(body)
        && let Some(msg) = val.get("message").and_then(serde_json::Value::as_str)
    {
        return msg.to_string();
    }
    let trimmed = body.trim();
    if trimmed.chars().count() > 240 {
        let short: String = trimmed.chars().take(240).collect();
        format!("{short}...")
    } else if trimmed.is_empty() {
        "empty HTTP response".to_string()
    } else {
        trimmed.to_string()
    }
}

pub(crate) fn percent_encode_path_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}
