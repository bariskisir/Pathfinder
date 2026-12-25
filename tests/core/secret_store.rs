use crate::foundation::{
    AppSettings, Error, default_credentials_path, delete_secret, delete_secret_at, load_secret, load_secret_at,
    store_secret, store_secret_at,
};

#[test]
fn secret_store_rejects_empty_identifiers_and_values() {
    assert!(matches!(store_secret("", "acct", "tok"), Err(Error::InvalidInput(_))));
    assert!(matches!(store_secret("svc", "   ", "tok"), Err(Error::InvalidInput(_))));
    assert!(matches!(store_secret("svc", "acct", "   "), Err(Error::InvalidInput(_))));
    assert!(matches!(load_secret("", "acct"), Err(Error::InvalidInput(_))));
    assert!(matches!(delete_secret("svc", ""), Err(Error::InvalidInput(_))));
}

#[test]
fn default_credentials_path_sits_next_to_preferences() {
    let creds = default_credentials_path();
    let prefs = AppSettings::default_file_path();
    assert_eq!(creds.parent(), prefs.parent());
    assert_eq!(creds.file_name().and_then(|n| n.to_str()), Some("credentials.json"));
}

#[test]
fn secret_store_json_round_trip_and_cleanup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("credentials.json");

    assert_eq!(load_secret_at(&path, "pathfinder-review-v2", "github:github.com").unwrap(), None);
    delete_secret_at(&path, "pathfinder-review-v2", "github:github.com").unwrap();
    assert!(!path.exists());

    store_secret_at(&path, "pathfinder-review-v2", "github:github.com", "gho_first").unwrap();
    assert!(path.exists());
    assert_eq!(
        load_secret_at(&path, "pathfinder-review-v2", "github:github.com").unwrap().as_deref(),
        Some("gho_first")
    );

    store_secret_at(&path, "pathfinder-review-v2", "github:github.com", "gho_updated").unwrap();
    store_secret_at(&path, "pathfinder-review-v2", "github:git.corp.local", "gho_corp").unwrap();
    store_secret_at(&path, "other-service", "acct", "tok_other").unwrap();

    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(raw.contains("\"pathfinder-review-v2\""));
    assert!(raw.contains("\"gho_updated\""));
    assert!(raw.contains("\"gho_corp\""));
    assert!(raw.contains("\"tok_other\""));

    delete_secret_at(&path, "pathfinder-review-v2", "github:github.com").unwrap();
    assert_eq!(load_secret_at(&path, "pathfinder-review-v2", "github:github.com").unwrap(), None);
    assert_eq!(
        load_secret_at(&path, "pathfinder-review-v2", "github:git.corp.local").unwrap().as_deref(),
        Some("gho_corp")
    );

    delete_secret_at(&path, "pathfinder-review-v2", "github:git.corp.local").unwrap();
    let raw_after = std::fs::read_to_string(&path).unwrap();
    assert!(!raw_after.contains("\"pathfinder-review-v2\""));
    assert_eq!(load_secret_at(&path, "other-service", "acct").unwrap().as_deref(), Some("tok_other"));
}

#[test]
fn secret_store_reports_corrupt_json() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("credentials.json");
    std::fs::write(&path, "{ invalid json").unwrap();
    assert!(matches!(load_secret_at(&path, "svc", "acct"), Err(Error::SecretStore(_))));
}
