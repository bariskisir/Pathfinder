use super::*;

#[test]
fn search_dirs_cover_macos_app_bundle_and_linux_install_layouts() {
    let mac_dirs = FilesystemLocaleSource::build_search_dirs(
        None,
        None,
        Some(PathBuf::from(
            "/Applications/Pathfinder.app/Contents/MacOS/pathfinder",
        )),
        None,
        PathBuf::from("/tmp/cfg"),
    );
    assert!(mac_dirs.contains(&PathBuf::from(
        "/Applications/Pathfinder.app/Contents/MacOS/../Resources/locales"
    )));

    let linux_dirs = FilesystemLocaleSource::build_search_dirs(
        None,
        Some(PathBuf::from("/tmp/mount_appdir")),
        Some(PathBuf::from("/usr/bin/pathfinder")),
        None,
        PathBuf::from("/tmp/cfg"),
    );
    assert!(linux_dirs.contains(&PathBuf::from(
        "/tmp/mount_appdir/usr/share/pathfinder/locales"
    )));
    assert!(linux_dirs.contains(&PathBuf::from("/usr/bin/../share/pathfinder/locales")));
}
