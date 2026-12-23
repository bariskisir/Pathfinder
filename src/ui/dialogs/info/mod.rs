mod about;
mod about_helpers;
mod diagnostics;

use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::Context;

pub fn render(
    app: &mut PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    match modal {
        ActiveModal::DiagnosticsDialog => diagnostics::render(app, p, cx),
        ActiveModal::AboutDialog => about::render(app, p, cx),
        _ => unreachable!(),
    }
}
