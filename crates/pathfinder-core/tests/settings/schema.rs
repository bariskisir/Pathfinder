use pathfinder_core::AppSettings;
use pretty_assertions::assert_eq;
use std::collections::BTreeSet;
use std::fs;

use crate::common::workspace_schema_path;

#[test]
fn generated_schema_covers_every_serialized_top_level_setting() {
    let serialized = serde_json::to_value(AppSettings::default()).unwrap();
    let serialized_keys: BTreeSet<String> =
        serialized.as_object().unwrap().keys().cloned().collect();

    let schema: serde_json::Value =
        serde_json::from_str(&AppSettings::json_schema_pretty().unwrap()).unwrap();
    let property_keys: BTreeSet<String> = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();

    assert_eq!(serialized_keys, property_keys);
}

#[test]
fn checked_in_schema_is_current_and_declares_opt_out_telemetry_default() {
    let generated = AppSettings::json_schema_pretty().unwrap();
    let checked_in = fs::read_to_string(workspace_schema_path())
        .expect("docs/schemas/settings.schema.json missing; run `just write-config-schema`")
        .replace("\r\n", "\n");

    assert_eq!(
        checked_in, generated,
        "docs/schemas/settings.schema.json drifted; run `just write-config-schema`"
    );

    let schema: serde_json::Value = serde_json::from_str(&checked_in).unwrap();
    assert_eq!(schema["properties"]["telemetry_enabled"]["default"], true);
    assert_eq!(schema["properties"]["schema_version"]["default"], 1);
}
