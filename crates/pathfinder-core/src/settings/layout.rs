use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// Persisted desktop window position, dimensions, and maximized state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct WindowBoundsState {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub maximized: bool,
}

impl WindowBoundsState {
    pub const MIN_WIDTH: f32 = 960.0;
    pub const MIN_HEIGHT: f32 = 600.0;

    /// Clamps persisted coordinates onto the best matching available display so
    /// disconnecting an external monitor never opens the window off-screen.
    /// Each display tuple is `(origin_x, origin_y, width, height)`.
    pub fn clamp_to_displays(self, displays: &[(f32, f32, f32, f32)]) -> Self {
        let mut width = if self.width.is_finite() {
            self.width.max(Self::MIN_WIDTH)
        } else {
            1260.0
        };
        let mut height = if self.height.is_finite() {
            self.height.max(Self::MIN_HEIGHT)
        } else {
            780.0
        };
        let mut x = if self.x.is_finite() { self.x } else { 80.0 };
        let mut y = if self.y.is_finite() { self.y } else { 60.0 };

        if displays.is_empty() {
            return Self {
                x,
                y,
                width,
                height,
                maximized: self.maximized,
            };
        }

        // Pick the display whose area overlaps the saved rect the most (or primary display).
        let target = displays
            .iter()
            .copied()
            .max_by(|a, b| {
                let oa = overlap_area((x, y, width, height), *a);
                let ob = overlap_area((x, y, width, height), *b);
                oa.partial_cmp(&ob).unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(displays[0]);

        let (dx, dy, dw, dh) = target;
        if dw > 0.0 {
            width = width.min(dw).max(Self::MIN_WIDTH.min(dw));
        }
        if dh > 0.0 {
            height = height.min(dh).max(Self::MIN_HEIGHT.min(dh));
        }

        let max_x = dx + (dw - width).max(0.0);
        let max_y = dy + (dh - height).max(0.0);
        if overlap_area((x, y, width, height), target) <= 0.0 {
            // Completely off-screen: center on target display.
            x = dx + ((dw - width) * 0.5).max(0.0);
            y = dy + ((dh - height) * 0.5).max(0.0);
        } else {
            x = x.clamp(dx, max_x);
            y = y.clamp(dy, max_y);
        }

        Self {
            x,
            y,
            width,
            height,
            maximized: self.maximized,
        }
    }
}

fn overlap_area(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> f32 {
    let x1 = a.0.max(b.0);
    let y1 = a.1.max(b.1);
    let x2 = (a.0 + a.2).min(b.0 + b.2);
    let y2 = (a.1 + a.3).min(b.1 + b.3);
    (x2 - x1).max(0.0) * (y2 - y1).max(0.0)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct PaneVisibility {
    pub repositories: bool,
    pub branches: bool,
    pub files: bool,
    pub changes: bool,
    pub commit: bool,
    pub journal: bool,
    pub output: bool,
}

impl PaneVisibility {
    /// Bitmask of all visible panes so resizable split containers automatically
    /// re-initialize clean proportions whenever the user toggles any pane.
    pub fn layout_mask(&self) -> u8 {
        (u8::from(self.repositories))
            | (u8::from(self.branches) << 1)
            | (u8::from(self.files) << 2)
            | (u8::from(self.changes) << 3)
            | (u8::from(self.commit) << 4)
            | (u8::from(self.journal) << 5)
            | (u8::from(self.output) << 6)
    }
}

impl Default for PaneVisibility {
    fn default() -> Self {
        Self {
            repositories: true,
            branches: true,
            files: true,
            changes: true,
            commit: false,
            journal: true,
            output: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct LayoutRatios {
    pub left_sidebar_px: f32,
    pub right_sidebar_px: f32,
    pub files_pane_ratio: f32,
    pub output_pane_px: f32,
    pub commit_pane_ratio: f32,
    pub wt_left_top_px: f32,
    pub wt_top_px: f32,
    pub review_top_px: f32,
    pub wf_left_top_px: f32,
    pub wf_center_top_px: f32,
    pub wf_right_px: f32,
    pub wf_right_top_px: f32,
    pub lg_right_px: f32,
    pub lg_details_top_px: f32,
    pub lg_bottom_px: f32,
    pub inspector_files_px: f32,
}

impl Default for LayoutRatios {
    fn default() -> Self {
        Self {
            left_sidebar_px: 195.0,
            right_sidebar_px: 380.0,
            files_pane_ratio: 0.45,
            output_pane_px: 120.0,
            commit_pane_ratio: 0.42,
            wt_left_top_px: 280.0,
            wt_top_px: 0.0,
            review_top_px: 0.0,
            wf_left_top_px: 290.0,
            wf_center_top_px: 330.0,
            wf_right_px: 280.0,
            wf_right_top_px: 280.0,
            lg_right_px: 380.0,
            lg_details_top_px: 210.0,
            lg_bottom_px: 260.0,
            inspector_files_px: 240.0,
        }
    }
}

/// Persisted column widths (in pixels) for mouse-resizable data tables across the UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct TableColumnWidths {
    pub files_name_px: f32,
    pub files_state_px: f32,
    pub commit_files_name_px: f32,
    pub commit_files_mod_px: f32,
    pub log_author_px: f32,
    pub log_date_px: f32,
    pub prefs_ll_key_px: f32,
    pub prefs_sc_cat_px: f32,
    pub prefs_sc_action_px: f32,
}

impl Default for TableColumnWidths {
    fn default() -> Self {
        Self {
            files_name_px: 230.0,
            files_state_px: 135.0,
            commit_files_name_px: 168.0,
            commit_files_mod_px: 92.0,
            log_author_px: 124.0,
            log_date_px: 112.0,
            prefs_ll_key_px: 290.0,
            prefs_sc_cat_px: 140.0,
            prefs_sc_action_px: 240.0,
        }
    }
}
