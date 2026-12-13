use pathfinder_core::AppSettings;

#[test]
fn ui_scale_normalization_clamps_and_snaps_to_five_percent_steps() {
    let mut settings = AppSettings::default();

    for (raw, expected) in [
        (0, 75),
        (74, 75),
        (75, 75),
        (76, 75),
        (77, 75),
        (78, 80),
        (99, 100),
        (100, 100),
        (101, 100),
        (102, 100),
        (103, 105),
        (298, 300),
        (300, 300),
        (900, 300),
    ] {
        settings.ui_scale_percent = raw;
        assert_eq!(
            settings.normalized_ui_scale_percent(),
            expected,
            "raw scale {raw}"
        );
        assert!(
            (settings.ui_scale_factor() - f32::from(expected) / 100.0).abs() < f32::EPSILON,
            "raw scale {raw}"
        );
    }
}
