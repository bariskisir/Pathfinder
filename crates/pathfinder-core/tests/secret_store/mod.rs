use pathfinder_core::{Error, delete_secret, load_secret, store_secret};

#[test]
fn secret_store_rejects_empty_identifiers_and_values() {
    assert!(matches!(
        store_secret("", "acct", "tok"),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        store_secret("svc", "   ", "tok"),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        store_secret("svc", "acct", "   "),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        load_secret("", "acct"),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        delete_secret("svc", ""),
        Err(Error::InvalidInput(_))
    ));
}
