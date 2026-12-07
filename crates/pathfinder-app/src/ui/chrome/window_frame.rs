use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::app_logo_image;
use gpui_kit::component::TitleBar;
use gpui_kit::{
    AnyElement, App, ClickEvent, Decorations, IntoElement, ObjectFit, ParentElement, Pixels, Size,
    Styled, StyledImage, TitlebarOptions, Window, WindowBounds, WindowDecorations, WindowKind,
    WindowOptions, div, img, px,
};
use pathfinder_core::{APP_NAME, PathFinderPalette};

/// Builds consistent cross-platform `WindowOptions` for main and detached Pathfinder OS windows:
/// - Requests native OS server-side decorations (`WindowDecorations::Server`) on Windows, macOS,
///   Linux X11, and KDE/Wayland (`appears_transparent: false` keeps full native titlebar + controls).
/// - Sets `app_id = "Pathfinder"` matching `StartupWMClass=Pathfinder` on Linux docks/compositors.
///
/// Note: `gpui_kit::open_window` mounts `gpui_base::Root`, whose `gpui_component` `RootPlugin`
/// already wraps every window in `gpui_kit::component::window_border()` (outer 1px border,
/// client shadow inset, and 8-edge resize handles) under `Decorations::Client`. Application
/// views must NOT wrap themselves in `window_border()` a second time, or the nested inset
/// exposes `Root`'s opaque background as an unwanted outer frame on Linux Wayland CSD.
pub fn build_os_window_options(
    title: String,
    window_bounds: WindowBounds,
    min_size: Size<Pixels>,
) -> WindowOptions {
    WindowOptions {
        kind: WindowKind::Normal,
        window_bounds: Some(window_bounds),
        window_min_size: Some(min_size),
        window_decorations: Some(WindowDecorations::Server),
        app_id: Some(APP_NAME.to_string()),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: false,
            traffic_light_position: None,
        }),
        focus: true,
        show: true,
        is_movable: true,
        is_resizable: true,
        is_minimizable: true,
        ..Default::default()
    }
}

pub(crate) type WindowCloseHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Renders a native-feeling client-side title bar (emblem, live title, drag-to-move, double-click
/// maximize/restore, right-click window menu, and desktop-layout minimize/maximize/close buttons)
/// ONLY when the OS compositor falls back to `Decorations::Client` (e.g., GNOME Wayland / Mutter).
/// Returns `None` on Windows, macOS, X11, and KDE Wayland where server-side titlebars are active.
pub(crate) fn render_csd_titlebar(
    title: String,
    p: &PathFinderPalette,
    window: &Window,
    on_close: Option<WindowCloseHandler>,
) -> Option<AnyElement> {
    if !matches!(window.window_decorations(), Decorations::Client { .. }) {
        return None;
    }
    let mut bar = TitleBar::new()
        .bg(color_to_hsla(p.title_bar_bg))
        .border_color(color_to_hsla(p.border))
        .text_color(color_to_hsla(p.title_bar_fg));
    if let Some(cb) = on_close {
        bar = bar.on_close_window(move |evt, w, cx| cb(evt, w, cx));
    }
    Some(
        bar.child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .overflow_hidden()
                .child(
                    img(app_logo_image())
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded(px(3.0))
                        .object_fit(ObjectFit::Contain)
                        .flex_shrink_0(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(color_to_hsla(p.title_bar_fg))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(title),
                ),
        )
        .into_any_element(),
    )
}
