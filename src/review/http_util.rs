use crate::foundation::APP_VERSION;
use crate::review::error::{ReviewError, ReviewResult};
use serde::de::DeserializeOwned;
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
    if trimmed.is_empty() { input.to_string() } else { input.replace(trimmed, "<REDACTED>") }
}

pub(crate) fn read_json_with_links<T: DeserializeOwned>(
    mut resp: ureq::http::Response<ureq::Body>,
    token: &str,
) -> ReviewResult<(T, Option<String>)> {
    let status = resp.status().as_u16();
    let link = resp.headers().get("Link").and_then(|v| v.to_str().ok()).map(str::to_string);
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
        return Err(ReviewError::HttpStatus { status, message: redact_secret(&msg, token) });
    }

    let parsed =
        serde_json::from_str(&text).map_err(|e| ReviewError::Parse(redact_secret(&e.to_string(), token)))?;
    Ok((parsed, link))
}

pub(crate) fn read_json_response<T: DeserializeOwned>(
    resp: ureq::http::Response<ureq::Body>,
    token: &str,
) -> ReviewResult<T> {
    Ok(read_json_with_links(resp, token)?.0)
}

pub(crate) fn parse_link_pagination(link_header: Option<&str>) -> (bool, Option<u32>) {
    let Some(raw) = link_header else {
        return (false, None);
    };
    let mut has_next = false;
    let mut last_page = None;
    for part in raw.split(',') {
        let is_next = part.contains("rel=\"next\"");
        let is_last = part.contains("rel=\"last\"");
        if is_next {
            has_next = true;
        }
        if is_last
            && let Some(start) = part.find('<')
            && let Some(end) = part[start + 1..].find('>')
        {
            let url = &part[start + 1..start + 1 + end];
            if let Some(q) = url.split_once('?').map(|(_, q)| q) {
                for kv in q.split('&') {
                    if let Some(val) = kv.strip_prefix("page=") {
                        last_page = val.parse::<u32>().ok();
                    }
                }
            }
        }
    }
    (has_next, last_page)
}

pub(crate) fn ensure_success_response(
    mut resp: ureq::http::Response<ureq::Body>,
    token: &str,
) -> ReviewResult<()> {
    let status = resp.status().as_u16();
    let text = resp.body_mut().with_config().limit(MAX_RESPONSE_BYTES).read_to_string().unwrap_or_default();

    if status == 401 || status == 403 {
        let msg = extract_api_message(&text);
        return Err(ReviewError::Unauthorized(redact_secret(&msg, token)));
    }
    if !(200..300).contains(&status) {
        let msg = extract_api_message(&text);
        return Err(ReviewError::HttpStatus { status, message: redact_secret(&msg, token) });
    }
    Ok(())
}

fn extract_api_message(body: &str) -> String {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(body)
        && let Some(msg) = val.get("message").and_then(serde_json::Value::as_str)
    {
        let details: Vec<&str> = val
            .get("errors")
            .and_then(serde_json::Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        item.as_str()
                            .or_else(|| item.get("message").and_then(serde_json::Value::as_str))
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                    })
                    .collect()
            })
            .unwrap_or_default();
        return if details.is_empty() { msg.to_string() } else { format!("{msg}: {}", details.join("; ")) };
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
            let _ = std::fmt::Write::write_fmt(&mut out, format_args!("%{byte:02X}"));
        }
    }
    out
}
