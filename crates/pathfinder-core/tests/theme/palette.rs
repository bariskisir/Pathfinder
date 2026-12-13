use pathfinder_core::PathFinderPalette;
use pathfinder_core::ResolvedThemeMode;
use pretty_assertions::assert_eq;
use std::collections::HashSet;

#[test]
fn for_mode_returns_the_canonical_palette() {
    assert_eq!(
        PathFinderPalette::for_mode(ResolvedThemeMode::Dark),
        PathFinderPalette::dark()
    );
    assert_eq!(
        PathFinderPalette::for_mode(ResolvedThemeMode::Light),
        PathFinderPalette::light()
    );
    assert_eq!(PathFinderPalette::dark().mode, ResolvedThemeMode::Dark);
    assert_eq!(PathFinderPalette::light().mode, ResolvedThemeMode::Light);
}

#[test]
fn graph_lanes_are_distinct_opaque_colors() {
    for palette in [PathFinderPalette::dark(), PathFinderPalette::light()] {
        let lanes: HashSet<_> = palette.graph_lanes.iter().copied().collect();

        assert_eq!(
            lanes.len(),
            palette.graph_lanes.len(),
            "{} graph lanes must be unique",
            palette.name
        );
        assert!(
            palette.graph_lanes.iter().all(|lane| lane.a == 255),
            "{} graph lanes must be opaque",
            palette.name
        );
    }
}
