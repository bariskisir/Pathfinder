use super::helpers::{click_selector, draw, init_app};
use gpui_kit::TestAppContext;
use pathfinder_app::state::ActiveModal;
use pathfinder_git::{SshHostKeyStatus, SshHostVerificationPrompt};
use pretty_assertions::assert_eq;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const TEST_ED25519_B64: &str =
    "AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl";
const TEST_ED25519_FP: &str = "SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU";

#[gpui_kit::test]
fn test_ssh_host_verify_unknown_accept_persists_known_hosts_and_retries(cx: &mut TestAppContext) {
    let (_dir, _sp, app, vcx) = init_app(cx, None, false);
    let kh_dir = tempfile::tempdir().unwrap();
    let kh_path = kh_dir.path().join(".ssh").join("known_hosts");

    let retried = Arc::new(AtomicBool::new(false));
    let retried_cb = Arc::clone(&retried);

    let prompt = SshHostVerificationPrompt {
        status: SshHostKeyStatus::Unknown,
        server_display: "github.com:22".into(),
        known_hosts_entry_host: "github.com".into(),
        key_type: "ssh-ed25519".into(),
        key_type_display: "Ed25519".into(),
        key_base64: TEST_ED25519_B64.into(),
        fingerprint: TEST_ED25519_FP.into(),
        known_hosts_path: kh_path.clone(),
        offending_hosts: Vec::new(),
        details: "Host key verification failed.".into(),
    };

    app.update(vcx, |a, cx| {
        a.open_ssh_host_verification_modal(
            prompt,
            None,
            Some(Box::new(move |_, _| {
                retried_cb.store(true, Ordering::SeqCst);
            })),
            cx,
        );
    });
    draw(vcx);

    assert!(vcx.debug_bounds("ssh-host-verify-dialog").is_some());
    assert!(vcx.debug_bounds("ssh-host-badge-unknown").is_some());
    assert!(vcx.debug_bounds("ssh-host-badge-changed").is_none());
    assert!(vcx.debug_bounds("ssh-host-server-value").is_some());
    assert!(vcx.debug_bounds("ssh-host-fingerprint-value").is_some());
    assert!(vcx.debug_bounds("ssh-host-accept").is_some());
    assert!(vcx.debug_bounds("ssh-host-reject").is_some());

    click_selector(vcx, "ssh-host-accept");
    vcx.run_until_parked();

    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
    });
    assert!(
        retried.load(Ordering::SeqCst),
        "accepting SSH host key must invoke pending retry"
    );
    let written = fs::read_to_string(&kh_path).unwrap();
    assert_eq!(
        written,
        format!("github.com ssh-ed25519 {TEST_ED25519_B64}\n")
    );
}

#[gpui_kit::test]
fn test_ssh_host_verify_changed_reject_and_accept_updates_known_hosts(cx: &mut TestAppContext) {
    let (_dir, _sp, app, vcx) = init_app(cx, None, false);
    let kh_dir = tempfile::tempdir().unwrap();
    let kh_path = kh_dir.path().join("known_hosts");
    let original_content =
        "other.example.com ssh-ed25519 AAAAKEEP\ngithub.com ssh-ed25519 AAAAOLDKEY\n";
    fs::write(&kh_path, original_content).unwrap();

    let retried_on_reject = Arc::new(AtomicBool::new(false));
    let retried_on_reject_cb = Arc::clone(&retried_on_reject);

    let prompt = SshHostVerificationPrompt {
        status: SshHostKeyStatus::Changed,
        server_display: "github.com:22".into(),
        known_hosts_entry_host: "github.com".into(),
        key_type: "ssh-ed25519".into(),
        key_type_display: "Ed25519".into(),
        key_base64: TEST_ED25519_B64.into(),
        fingerprint: TEST_ED25519_FP.into(),
        known_hosts_path: kh_path.clone(),
        offending_hosts: vec!["github.com".into()],
        details: "WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!".into(),
    };

    app.update(vcx, |a, cx| {
        a.open_ssh_host_verification_modal(
            prompt.clone(),
            Some(ActiveModal::ManageRemotes {
                editing_remote: None,
                fetch_after_add: true,
                test_status: None,
            }),
            Some(Box::new(move |_, _| {
                retried_on_reject_cb.store(true, Ordering::SeqCst);
            })),
            cx,
        );
    });
    draw(vcx);

    assert!(vcx.debug_bounds("ssh-host-verify-dialog").is_some());
    assert!(vcx.debug_bounds("ssh-host-badge-changed").is_some());
    assert!(vcx.debug_bounds("ssh-host-badge-unknown").is_none());

    // Rejecting must not modify known_hosts, must not invoke retry, and must restore ManageRemotes.
    click_selector(vcx, "ssh-host-reject");
    vcx.run_until_parked();

    assert!(!retried_on_reject.load(Ordering::SeqCst));
    assert_eq!(fs::read_to_string(&kh_path).unwrap(), original_content);
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            a.modal,
            ActiveModal::ManageRemotes {
                test_status: Some((false, _)),
                ..
            }
        ));
    });

    // Accepting the changed key must replace the old entry while keeping unrelated hosts.
    let retried_on_accept = Arc::new(AtomicBool::new(false));
    let retried_on_accept_cb = Arc::clone(&retried_on_accept);
    app.update(vcx, |a, cx| {
        a.open_ssh_host_verification_modal(
            prompt,
            None,
            Some(Box::new(move |_, _| {
                retried_on_accept_cb.store(true, Ordering::SeqCst);
            })),
            cx,
        );
    });
    draw(vcx);

    click_selector(vcx, "ssh-host-accept");
    vcx.run_until_parked();

    assert!(retried_on_accept.load(Ordering::SeqCst));
    let updated = fs::read_to_string(&kh_path).unwrap();
    assert!(updated.contains("other.example.com ssh-ed25519 AAAAKEEP"));
    assert!(!updated.contains("AAAAOLDKEY"));
    assert!(updated.contains(&format!("github.com ssh-ed25519 {TEST_ED25519_B64}")));
}
