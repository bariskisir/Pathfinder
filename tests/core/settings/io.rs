use crate::foundation::AppSettings;
use pretty_assertions::assert_eq;
use std::path::PathBuf;

#[test]
fn reorder_repo_and_set_group_update_order_and_group() {
    let mut settings = AppSettings::default();
    let p1 = PathBuf::from("/repos/one");
    let p2 = PathBuf::from("/repos/two");
    let p3 = PathBuf::from("/repos/three");

    settings.register_repo(p1.clone());
    settings.register_repo(p2.clone());
    settings.register_repo(p3.clone());
    settings.set_repo_group(&p1, "Work");
    settings.set_repo_group(&p2, "Work");
    settings.set_repo_group(&p3, "Personal");

    assert!(settings.reorder_repo(&p3, &p1));
    assert_eq!(settings.recent_repos[0].path, p3);
    assert_eq!(settings.recent_repos[0].group.as_deref(), Some("Work"));
    assert!(!settings.reorder_repo(&p3, &p3));
}
