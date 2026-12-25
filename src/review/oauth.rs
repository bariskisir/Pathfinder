use crate::review::error::{ReviewError, ReviewResult};
use crate::review::http_util::{make_agent, read_json_response, redact_secret, user_agent};
use serde::Deserialize;

pub const GITHUB_OAUTH_CLIENT_ID: &str = "Ov23liedaTgAC3YeLNf7";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFlowChallenge {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DevicePollOutcome {
    Pending,
    SlowDown(u64),
    Authorized(String),
    Expired,
    Denied,
    Failed(String),
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct DeviceCodeResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    interval: u64,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct DeviceTokenResponse {
    access_token: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
    interval: Option<u64>,
}

fn web_base_url(host: &str) -> String {
    let trimmed = host.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("github.com") {
        "https://github.com".to_string()
    } else if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.trim_end_matches('/').to_string()
    } else {
        format!("https://{}", trimmed.trim_end_matches('/'))
    }
}

pub fn start_github_device_flow(host: &str) -> ReviewResult<DeviceFlowChallenge> {
    start_github_device_flow_at(&web_base_url(host), GITHUB_OAUTH_CLIENT_ID)
}

pub fn start_github_device_flow_at(base_url: &str, client_id: &str) -> ReviewResult<DeviceFlowChallenge> {
    let url = format!("{}/login/device/code", base_url.trim_end_matches('/'));
    let agent = make_agent();
    let resp = agent
        .post(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/json")
        .send_form([("client_id", client_id), ("scope", "repo read:user")])
        .map_err(|e| ReviewError::Network(e.to_string()))?;
    let parsed: DeviceCodeResponse = read_json_response(resp, "")?;
    if let Some(err) = parsed.error {
        let msg = parsed.error_description.unwrap_or(err);
        return Err(ReviewError::HttpStatus { status: 400, message: msg });
    }
    if parsed.device_code.is_empty() || parsed.user_code.is_empty() || parsed.verification_uri.is_empty() {
        return Err(ReviewError::Parse("incomplete device flow response from GitHub".to_string()));
    }
    Ok(DeviceFlowChallenge {
        device_code: parsed.device_code,
        user_code: parsed.user_code,
        verification_uri: parsed.verification_uri,
        expires_in: parsed.expires_in.max(60),
        interval: parsed.interval.max(5),
    })
}

pub fn poll_github_device_token(host: &str, device_code: &str) -> ReviewResult<DevicePollOutcome> {
    poll_github_device_token_at(&web_base_url(host), GITHUB_OAUTH_CLIENT_ID, device_code)
}

pub fn poll_github_device_token_at(
    base_url: &str,
    client_id: &str,
    device_code: &str,
) -> ReviewResult<DevicePollOutcome> {
    let url = format!("{}/login/oauth/access_token", base_url.trim_end_matches('/'));
    let agent = make_agent();
    let resp = agent
        .post(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/json")
        .send_form([
            ("client_id", client_id),
            ("device_code", device_code),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ])
        .map_err(|e| ReviewError::Network(e.to_string()))?;
    let parsed: DeviceTokenResponse = read_json_response(resp, "")?;
    if let Some(token) = parsed.access_token.filter(|s| !s.trim().is_empty()) {
        return Ok(DevicePollOutcome::Authorized(token));
    }
    match parsed.error.as_deref() {
        Some("authorization_pending") => Ok(DevicePollOutcome::Pending),
        Some("slow_down") => Ok(DevicePollOutcome::SlowDown(parsed.interval.unwrap_or(10).max(5))),
        Some("expired_token") => Ok(DevicePollOutcome::Expired),
        Some("access_denied") => Ok(DevicePollOutcome::Denied),
        Some(other) => {
            let desc = parsed.error_description.unwrap_or_else(|| other.to_string());
            Ok(DevicePollOutcome::Failed(redact_secret(&desc, device_code)))
        }
        None => Ok(DevicePollOutcome::Pending),
    }
}
