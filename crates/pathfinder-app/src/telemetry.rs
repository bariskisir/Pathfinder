//! Privacy-bounded Microsoft Application Insights startup telemetry.
//!
//! At most one `app.startup` event is sent per process when the user keeps the
//! default-on telemetry preference enabled. The payload contains only an
//! anonymous installation ID, application version, operating system, and UI
//! locale. Repository names, paths, remotes, diffs, and other content never
//! leave the machine.

use chrono::SecondsFormat;
use chrono::Utc;
use pathfinder_core::APP_NAME;
use pathfinder_core::APP_VERSION;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;
use uuid::Uuid;

const APPLICATION_INSIGHTS_CONNECTION_STRING: &str = "InstrumentationKey=57d6037c-32f2-4e33-8afc-9bca358e1edc;IngestionEndpoint=https://northeurope-2.in.applicationinsights.azure.com/;LiveEndpoint=https://northeurope.livediagnostics.monitor.azure.com/;ApplicationId=ff3ae8d8-26c5-4100-ab92-7eb53497d2bf";

const IDENTITY_FILE_NAME: &str = "telemetry.json";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

static STARTUP_TRACKED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, PartialEq, Eq)]
struct ApplicationInsightsEndpoint {
    instrumentation_key: String,
    ingestion_url: String,
}

/// Extracts the ingestion identity and endpoint from an Application Insights
/// connection string.
fn parse_connection_string(connection_string: &str) -> Option<ApplicationInsightsEndpoint> {
    let mut instrumentation_key = None;
    let mut ingestion_endpoint = None;
    for field in connection_string
        .split(';')
        .filter(|field| !field.is_empty())
    {
        let Some((name, value)) = field.split_once('=') else {
            continue;
        };
        match name {
            "InstrumentationKey" => instrumentation_key = Some(value.to_string()),
            "IngestionEndpoint" => ingestion_endpoint = Some(value.to_string()),
            _ => {}
        }
    }
    let instrumentation_key = instrumentation_key.filter(|key| !key.is_empty())?;
    let ingestion_endpoint = ingestion_endpoint.filter(|endpoint| !endpoint.is_empty())?;
    Some(ApplicationInsightsEndpoint {
        instrumentation_key,
        ingestion_url: format!("{}/v2/track", ingestion_endpoint.trim_end_matches('/')),
    })
}

/// Loads the durable anonymous installation ID, creating it atomically after
/// missing or malformed data.
fn load_or_create_installation_id(path: &Path) -> anyhow::Result<String> {
    if let Ok(contents) = fs::read_to_string(path)
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(&contents)
        && value.get("revision").and_then(serde_json::Value::as_u64) == Some(1)
        && let Some(id) = value
            .get("installationId")
            .and_then(serde_json::Value::as_str)
        && Uuid::parse_str(id).is_ok()
    {
        return Ok(id.to_string());
    }

    let installation_id = Uuid::new_v4().to_string();
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::Builder::new()
        .prefix(".telemetry-")
        .suffix(".tmp")
        .tempfile_in(parent)?;
    let identity = serde_json::json!({
        "revision": 1,
        "installationId": &installation_id,
    });
    temporary.write_all(serde_json::to_string_pretty(&identity)?.as_bytes())?;
    temporary.write_all(b"\n")?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(installation_id)
}

fn startup_payload(
    instrumentation_key: &str,
    installation_id: &str,
    version: &str,
    platform: &str,
    locale: &str,
) -> serde_json::Value {
    serde_json::json!({
        "name": format!(
            "Microsoft.ApplicationInsights.{}.Event",
            instrumentation_key.replace('-', "")
        ),
        "time": Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        "iKey": instrumentation_key,
        "tags": {
            "ai.application.ver": version,
            "ai.user.id": installation_id,
        },
        "data": {
            "baseType": "EventData",
            "baseData": {
                "ver": 2,
                "name": "app.startup",
                "properties": {
                    "appName": APP_NAME,
                    "version": version,
                    "platform": platform,
                    "locale": locale,
                },
            },
        },
    })
}

/// Sends at most one startup event per process when telemetry is enabled.
///
/// This function performs blocking network and filesystem I/O and must be
/// called from a background executor, never from the GPUI foreground thread.
pub fn track_startup(enabled: bool, locale: &str) -> anyhow::Result<()> {
    if !enabled || STARTUP_TRACKED.swap(true, Ordering::Relaxed) {
        return Ok(());
    }

    let endpoint = parse_connection_string(APPLICATION_INSIGHTS_CONNECTION_STRING)
        .ok_or_else(|| anyhow::anyhow!("application insights connection string is invalid"))?;
    let installation_id =
        load_or_create_installation_id(&pathfinder_core::config_dir().join(IDENTITY_FILE_NAME))?;
    let payload = startup_payload(
        &endpoint.instrumentation_key,
        &installation_id,
        APP_VERSION,
        std::env::consts::OS,
        locale,
    );
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .build()
        .into();
    let user_agent = format!("{APP_NAME}/{APP_VERSION}");
    agent
        .post(endpoint.ingestion_url.as_str())
        .header("User-Agent", user_agent.as_str())
        .send_json(&payload)?;
    Ok(())
}

#[cfg(test)]
#[path = "../tests/unit/telemetry.rs"]
mod tests;
