use super::{MenuEntry, item, item_if};
use crate::review::ReviewProviderKind;
use crate::state::PathFinderApp;

pub(super) fn build_review_menu(app: &PathFinderApp) -> Vec<MenuEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let can_use_prs = app.active_tab().is_some() && app.review_ui.has_any_auth;

    vec![
        item_if(
            "rev-prs",
            t("menu.review.pull_requests"),
            "",
            can_use_prs,
            Box::new(|a, w, cx| a.open_review_board(false, w, cx)),
        ),
        item_if(
            "rev-create",
            t("menu.review.create_pr"),
            "",
            can_use_prs,
            Box::new(|a, w, cx| a.open_review_board(true, w, cx)),
        ),
        MenuEntry::Separator,
        item(
            "rev-configure",
            t("menu.review.configure"),
            "",
            Box::new(|a, w, cx| a.open_review_configure_modal(ReviewProviderKind::GitHub, w, cx)),
        ),
    ]
}
