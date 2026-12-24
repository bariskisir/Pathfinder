use super::*;

#[test]
fn search_dirs_cover_macos_app_bundle_and_linux_install_layouts() {
    let mac_dirs = FilesystemLocaleSource::build_search_dirs(
        None,
        None,
        Some(
            PathBuf::from(if cfg!(windows) { "C:/" } else { "/" })
                .join("Applications/Pathfinder.app/Contents/MacOS/pathfinder"),
        ),
        PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/cfg"),
    );
    assert!(
        mac_dirs.contains(
            &PathBuf::from(if cfg!(windows) { "C:/" } else { "/" })
                .join("Applications/Pathfinder.app/Contents/MacOS/../Resources/locales")
        )
    );

    let linux_dirs = FilesystemLocaleSource::build_search_dirs(
        None,
        Some(PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/mount_appdir")),
        Some(PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("usr/bin/pathfinder")),
        PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("tmp/cfg"),
    );
    assert!(
        linux_dirs.contains(
            &PathBuf::from(if cfg!(windows) { "C:/" } else { "/" })
                .join("tmp/mount_appdir/usr/share/pathfinder/locales")
        )
    );
    assert!(linux_dirs.contains(
        &PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join("usr/bin/../share/pathfinder/locales")
    ));
}
