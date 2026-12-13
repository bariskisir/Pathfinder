use super::*;
use pretty_assertions::assert_eq;
use std::fs;
use tempfile::TempDir;

#[test]
fn connection_string_parsing_extracts_ingestion_target() {
    let endpoint = parse_connection_string(
        "InstrumentationKey=abc-123;IngestionEndpoint=https://example.test/;LiveEndpoint=https://live.test/",
    )
    .unwrap();
    assert_eq!(
        endpoint,
        ApplicationInsightsEndpoint {
            instrumentation_key: "abc-123".to_string(),
            ingestion_url: "https://example.test/v2/track".to_string(),
        }
    );
}

#[test]
fn connection_string_parsing_rejects_missing_fields() {
    assert!(parse_connection_string("IngestionEndpoint=https://example.test/").is_none());
    assert!(parse_connection_string("InstrumentationKey=abc-123").is_none());
    assert!(parse_connection_string("").is_none());
}

#[test]
fn installation_id_is_created_once_and_reused() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("telemetry.json");

    let created = load_or_create_installation_id(&path).unwrap();
    let reused = load_or_create_installation_id(&path).unwrap();
    assert_eq!(created, reused);
    assert!(Uuid::parse_str(&created).is_ok());

    let persisted: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(persisted["revision"].as_u64(), Some(1));
    assert_eq!(persisted["installationId"].as_str(), Some(created.as_str()));
}

#[test]
fn malformed_installation_id_is_replaced() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("telemetry.json");
    fs::write(&path, "{\"revision\":1,\"installationId\":\"not-a-uuid\"}").unwrap();

    let replacement = load_or_create_installation_id(&path).unwrap();
    assert!(Uuid::parse_str(&replacement).is_ok());
    assert_ne!(replacement, "not-a-uuid");
}

#[test]
fn startup_payload_contains_only_bounded_metadata() {
    let payload = startup_payload("key-123", "installation", "0.9.0", "windows", "tr");
    assert_eq!(
        payload["name"].as_str(),
        Some("Microsoft.ApplicationInsights.key123.Event")
    );
    assert_eq!(
        payload["tags"]["ai.application.ver"].as_str(),
        Some("0.9.0")
    );
    assert_eq!(payload["tags"]["ai.user.id"].as_str(), Some("installation"));
    assert_eq!(
        payload["data"]["baseData"]["name"].as_str(),
        Some("app.startup")
    );

    let properties = payload["data"]["baseData"]["properties"]
        .as_object()
        .unwrap();
    assert_eq!(properties.len(), 4);
    assert_eq!(properties["appName"].as_str(), Some("Pathfinder"));
    assert_eq!(properties["version"].as_str(), Some("0.9.0"));
    assert_eq!(properties["platform"].as_str(), Some("windows"));
    assert_eq!(properties["locale"].as_str(), Some("tr"));
}

#[test]
fn disabled_telemetry_returns_without_side_effects() {
    assert!(track_startup(false, "en").is_ok());
}
