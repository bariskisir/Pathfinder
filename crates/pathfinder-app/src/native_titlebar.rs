use gpui_kit::Window;
use pathfinder_core::{ColorRgba, PathFinderPalette};

/// Encodes an RGB palette color as a Win32 `COLORREF` (`0x00BBGGRR`).
pub fn color_to_win32_colorref(c: ColorRgba) -> u32 {
    ((c.b as u32) << 16) | ((c.g as u32) << 8) | (c.r as u32)
}

/// Synchronizes the native OS window title bar (and frame on Windows 10/11) with
/// Pathfinder's resolved Light or Dark theme immediately at startup and on live theme switches.
#[cfg(target_os = "windows")]
pub fn sync_native_window_titlebar(window: &Window, palette: &PathFinderPalette) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    use std::mem::size_of;

    const DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1: u32 = 19;
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_CAPTION_COLOR: u32 = 35;
    const DWMWA_TEXT_COLOR: u32 = 36;

    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;

    const RDW_INVALIDATE: u32 = 0x0001;
    const RDW_FRAME: u32 = 0x0400;

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            dw_attribute: u32,
            pv_attribute: *const c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowPos(
            hwnd: *mut c_void,
            hwnd_insert_after: *mut c_void,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
        fn RedrawWindow(
            hwnd: *mut c_void,
            lprc_update: *const c_void,
            hrgn_update: *mut c_void,
            flags: u32,
        ) -> i32;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get() as *mut c_void;
    let dark_mode: i32 = i32::from(palette.mode.is_dark());
    let caption_color = color_to_win32_colorref(palette.title_bar_bg);
    let text_color = color_to_win32_colorref(palette.title_bar_fg);
    let border_color = color_to_win32_colorref(palette.border);

    unsafe {
        let hr = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_mode as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );
        if hr < 0 {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1,
                &dark_mode as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
        }
        // Windows 11 caption/text/border colors (gracefully ignored on Windows 10).
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption_color as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            &text_color as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border_color as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        );
        // Trigger immediate non-client frame repaint without stealing focus.
        let _ = SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        let _ = RedrawWindow(
            hwnd,
            std::ptr::null(),
            std::ptr::null_mut(),
            RDW_FRAME | RDW_INVALIDATE,
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub fn sync_native_window_titlebar(_window: &Window, _palette: &PathFinderPalette) {}

#[cfg(test)]
mod tests {
    use super::color_to_win32_colorref;
    use pathfinder_core::{ColorRgba, PathFinderPalette, ResolvedThemeMode};

    #[test]
    fn colorref_encodes_bgr_order_for_light_and_dark_titlebars() {
        let light = PathFinderPalette::for_mode(ResolvedThemeMode::Light);
        let dark = PathFinderPalette::for_mode(ResolvedThemeMode::Dark);
        assert_eq!(
            color_to_win32_colorref(ColorRgba::from_hex_u32(0x123456)),
            0x0056_3412
        );
        assert_eq!(color_to_win32_colorref(light.title_bar_bg), 0x00F0_F1F2);
        assert_eq!(color_to_win32_colorref(dark.title_bar_bg), 0x001D_1817);
    }
}
