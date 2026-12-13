use pathfinder_updater::UpdateError;
use pathfinder_updater::compute_sha256_hex;
use pathfinder_updater::verify_sha256;
use pretty_assertions::assert_eq;

const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

#[test]
fn sha256_matches_known_nist_vectors() {
    assert_eq!(compute_sha256_hex(b"abc"), ABC_SHA256);
    assert_eq!(compute_sha256_hex(b""), EMPTY_SHA256);
}

#[test]
fn verification_accepts_case_insensitive_digests_and_reports_mismatches() {
    verify_sha256(b"abc", &ABC_SHA256.to_ascii_uppercase()).unwrap();
    verify_sha256(b"abc", &format!("  {ABC_SHA256}  ")).unwrap();

    match verify_sha256(b"abc", &"0".repeat(64)) {
        Err(UpdateError::ChecksumMismatch { expected, actual }) => {
            assert_eq!(expected, "0".repeat(64));
            assert_eq!(actual, ABC_SHA256);
        }
        other => panic!("expected ChecksumMismatch, got {other:?}"),
    }
}
