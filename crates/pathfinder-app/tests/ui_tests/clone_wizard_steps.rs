use super::common::prelude::*;

use std::path::Path;

pub fn verify_validation_and_finish(
    app_entity: &Entity<PathFinderApp>,
    src_dir_path: &Path,
    clone_parent_path: &Path,
    cx: &mut VisualTestContext,
) {
    // 4. Test validation guard: pointing destination at existing git repo must be rejected cleanly
    app_entity.update_in(cx, |app, window, cx| {
        let existing_parent = src_dir_path
            .parent()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let existing_name = src_dir_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        app.modal_input_2
            .update(cx, |s, cx| s.set_value(existing_parent, window, cx));
        app.modal_input_3
            .update(cx, |s, cx| s.set_value(existing_name, window, cx));
        app.finish_clone_wizard(cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert!(
            matches!(app.modal, ActiveModal::CloneRepo(_)),
            "Cloning into an existing Git repo must remain blocked on Step 3"
        );
    });

    // 5. Point Parent Directory to empty temp folder & click REAL Finish (`m-clone-ok`)!
    let dest_parent_str = clone_parent_path.to_string_lossy().into_owned();
    app_entity.update_in(cx, |app, window, cx| {
        app.modal_input_2
            .update(cx, |s, cx| s.set_value(dest_parent_str.clone(), window, cx));
        app.modal_input_3
            .update(cx, |s, cx| s.set_value("sample-project", window, cx));
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let finish_btn = cx
        .debug_bounds("m-clone-ok")
        .expect("Step 3 Finish button must exist");
    cx.simulate_mouse_move(finish_btn.center(), None, Default::default());
    cx.simulate_click(finish_btn.center(), Default::default());
    cx.run_until_parked();

    let expected_cloned = clone_parent_path.join("sample-project");
    assert!(
        expected_cloned.join(".git").is_dir(),
        "Real clone must create destination Git repository"
    );
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.modal, ActiveModal::None);
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.repo.repo_name(), "sample-project");
        assert_eq!(tab.status.branch.head_name.as_deref(), Some("release-1"));
    });
}
