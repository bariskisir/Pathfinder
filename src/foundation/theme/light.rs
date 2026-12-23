use super::color::ColorRgba;
use super::{PathFinderPalette, ResolvedThemeMode};

pub(super) fn light_palette() -> PathFinderPalette {
    let title_bar_bg = ColorRgba::from_hex_u32(0xECECEC);
    let sidebar_bg = ColorRgba::from_hex_u32(0xFFFFFF);
    let panel_bg = ColorRgba::from_hex_u32(0xECECEC);
    let editor_bg = sidebar_bg;
    let editor_fg = ColorRgba::from_hex_u32(0x202020);
    let widget_bg = ColorRgba::from_hex_u32(0xF6F6F6);
    let border = ColorRgba::from_hex_u32(0xCACACA);
    let input_border = ColorRgba::from_hex_u32(0xCACACA);
    let muted_fg = ColorRgba::from_hex_u32(0x78787C);
    let list_active_selection_bg = ColorRgba::from_hex_u32(0xDEE4F3);
    let list_hover_bg = ColorRgba::from_hex_u32(0xEAF0F9);

    PathFinderPalette {
        mode: ResolvedThemeMode::Light,
        name: "Light",
        panel_radius_px: 0,
        control_radius_px: 2,

        brand_accent: ColorRgba::from_hex_u32(0xF45B35),
        title_bar_bg,
        title_bar_fg: editor_fg,
        sidebar_bg,
        sidebar_fg: editor_fg,
        panel_bg,
        editor_bg,
        editor_fg,
        widget_bg,
        quick_input_bg: panel_bg,
        menu_bg: editor_bg,
        dialog_header_bg: ColorRgba::from_hex_u32(0xFFFFFF),
        dialog_footer_bg: ColorRgba::from_hex_u32(0xFFFFFF),
        tab_active_bg: editor_bg,
        tab_active_fg: editor_fg,
        tab_inactive_bg: title_bar_bg,
        tab_inactive_fg: muted_fg,

        input_border,
        border,

        accent_blue: ColorRgba::from_hex_u32(0x146BD2),
        accent_blue_hover: ColorRgba::from_hex_u32(0x1C7EEB),
        accent_blue_fg: ColorRgba::from_hex_u32(0xFFFFFF),
        focus_border: ColorRgba::from_hex_u32(0x1C7EEB),
        link_fg: ColorRgba::from_hex_u32(0x1C7EEB),

        status_bar_bg: title_bar_bg,
        status_bar_border: border,
        status_bar_accent_bg: ColorRgba::from_hex_u32(0x146BD2),
        status_bar_accent_fg: ColorRgba::from_hex_u32(0xFFFFFF),
        status_bar_warning_bg: ColorRgba::from_hex_u32(0xF9E3CD),
        status_bar_warning_fg: ColorRgba::from_hex_u32(0x9C5800),

        list_active_selection_bg,
        list_active_selection_fg: editor_fg,
        list_inactive_selection_bg: widget_bg,
        list_hover_bg,
        editor_selection_bg: list_active_selection_bg,
        line_number_active_fg: editor_fg,
        muted_fg,

        error_fg: ColorRgba::from_hex_u32(0xD72835),
        warning_fg: ColorRgba::from_hex_u32(0xE0A700),
        warning_bg: ColorRgba::from_hex_u32(0xF9E3CD),
        info_fg: ColorRgba::from_hex_u32(0x1C7EEB),
        outgoing_fg: ColorRgba::from_hex_u32(0x9C5800),
        incoming_fg: ColorRgba::from_hex_u32(0x177637),

        git_added: ColorRgba::from_hex_u32(0x008018),
        git_modified: ColorRgba::from_hex_u32(0xAE770C),
        git_deleted: ColorRgba::from_hex_u32(0xD72835),
        git_renamed: ColorRgba::from_hex_u32(0x0082A7),
        git_untracked: ColorRgba::from_hex_u32(0x177637),
        git_ignored: muted_fg,
        git_conflict: ColorRgba::from_hex_u32(0xE63F36),

        gutter_added: ColorRgba::from_hex_u32(0x008018),
        gutter_modified: ColorRgba::from_hex_u32(0xAE770C),
        gutter_deleted: ColorRgba::from_hex_u32(0xD72835),
        diff_inserted_line_bg: ColorRgba::from_hex_rgba_u32(0xE8FCE6FF),
        diff_inserted_word_bg: ColorRgba::from_hex_rgba_u32(0xBDEEB6FF),
        diff_removed_line_bg: ColorRgba::from_hex_rgba_u32(0xFEEBEEFF),
        diff_removed_word_bg: ColorRgba::from_hex_rgba_u32(0xFFC2C2FF),
        diff_modified_line_bg: ColorRgba::from_hex_rgba_u32(0xFFE1A148),
        diff_modified_word_bg: ColorRgba::from_hex_rgba_u32(0xFFE1A1CC),
        diff_modified_border: ColorRgba::from_hex_u32(0xAE770C),
        diff_hunk_bg: ColorRgba::from_hex_u32(0xE8F0FE),
        diff_hunk_fg: ColorRgba::from_hex_u32(0x146BD2),

        merge_current_header_bg: ColorRgba::from_hex_rgba_u32(0x36B59C80),
        merge_current_content_bg: ColorRgba::from_hex_rgba_u32(0x36B59C30),

        graph_ref_local: ColorRgba::from_hex_u32(0x0082A7),
        graph_ref_remote: ColorRgba::from_hex_u32(0xE63F36),
        graph_ref_base: ColorRgba::from_hex_u32(0x10992E),
        graph_lanes: [
            ColorRgba::from_hex_u32(0x1E5EC4),
            ColorRgba::from_hex_u32(0x2D8A3E),
            ColorRgba::from_hex_u32(0xC97400),
            ColorRgba::from_hex_u32(0xC2286E),
            ColorRgba::from_hex_u32(0x7A42C2),
            ColorRgba::from_hex_u32(0x168A82),
            ColorRgba::from_hex_u32(0xD14328),
            ColorRgba::from_hex_u32(0x8C7400),
            ColorRgba::from_hex_u32(0x0E7CB8),
            ColorRgba::from_hex_u32(0x4A8C1C),
            ColorRgba::from_hex_u32(0xBA5B12),
            ColorRgba::from_hex_u32(0xA6369A),
            ColorRgba::from_hex_u32(0x4A4EC4),
            ColorRgba::from_hex_u32(0x18875B),
            ColorRgba::from_hex_u32(0xB82834),
            ColorRgba::from_hex_u32(0x6D8218),
        ],
    }
}
