use super::{MenuEntry, item};
use crate::state::PathFinderApp;

pub(super) fn build_review_menu(app: &PathFinderApp) -> Vec<MenuEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();
    vec![
        item(
            "rev-prs",
            t("menu.review.pull_requests"),
            "",
            Box::new(|a, w, cx| a.open_review_board(false, w, cx)),
        ),
        item(
            "rev-create-pr",
            t("menu.review.create_pr"),
            "",
            Box::new(|a, w, cx| a.open_review_board(true, w, cx)),
        ),
        item(
            "rev-sync",
            t("menu.review.sync"),
            "Shift+F5",
            Box::new(|a, w, cx| {
                if a.active_tab().is_some_and(|tab| {
                    matches!(
                        tab.special_view,
                        crate::state::ActiveSpecialView::ReviewBoard { .. }
                    )
                }) {
                    a.sync_review_board(cx);
                } else {
                    a.open_review_board(false, w, cx);
                }
            }),
        ),
        MenuEntry::Separator,
        item(
            "rev-configure",
            t("menu.review.configure"),
            "",
            Box::new(PathFinderApp::open_review_configure_modal),
        ),
    ]
}
