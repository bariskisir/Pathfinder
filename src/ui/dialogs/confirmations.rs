use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp};
use crate::ui::widgets::{danger_btn, primary_btn, secondary_btn};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};

pub(super) fn render(
    app: &PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let t = |k: &str| app.t(k).to_owned();
    let mut actions = div().flex().flex_wrap().justify_end().gap(px(8.0));
    let (title, body) = match modal {
        ActiveModal::CommitComments { dialog, and_push } => {
            for (strip, key, id) in
                [(true, "prefs.comment_strip", "strip-comments"), (false, "prefs.comment_keep", "keep-comments")]
            {
                actions = actions.child(secondary_btn(
                    id,
                    t(key),
                    p,
                    cx,
                    Box::new(move |a, w, cx| {
                        a.close_inspector_modal(cx);
                        a.submit_commit(dialog, and_push, Some(strip), w, cx);
                    }),
                ));
            }
            (t("dialog.commit_title"), t("confirm.commit_comments"))
        }
        ActiveModal::ConfirmSync { origin } => {
            let title = t("toolbar.sync");
            let order = match app.settings.sync_order {
                crate::foundation::SyncOrder::PushThenPull => t("toolbar.sync_push_then_pull"),
                crate::foundation::SyncOrder::PullThenPush => t("toolbar.sync_pull_then_push"),
            };
            let repo = app.active_tab().map(|tab| tab.repo.repo_name()).unwrap_or_default();
            actions = actions.child(primary_btn(
                "confirm-sync",
                title.clone(),
                p,
                cx,
                Box::new(move |a, _, cx| {
                    a.close_inspector_modal(cx);
                    if a.active_session() == Some(origin) {
                        a.sync_repo(cx);
                    }
                }),
            ));
            (title, format!("{}\n{}", app.tf("confirm.sync", &[("repo", &repo)]), order))
        }
        ActiveModal::ConfirmTransfer { hashes, revert, origin } => {
            let title = t(if revert { "ctx.commit.revert" } else { "ctx.commit.cherry_pick" });
            let list = hashes
                .iter()
                .take(12)
                .map(|s| s.chars().take(8).collect::<String>())
                .collect::<Vec<_>>()
                .join(", ");
            let body =
                format!("{} ({})\n{}{}", title, hashes.len(), list, if hashes.len() > 12 { "…" } else { "" });
            actions = actions.child(primary_btn(
                "confirm-transfer",
                title.clone(),
                p,
                cx,
                Box::new(move |a, _, cx| {
                    if a.active_session() == Some(origin) {
                        a.execute_transfer(hashes.clone(), revert, cx);
                    }
                }),
            ));
            (title, body)
        }
        ActiveModal::DiscardLines { diff, lines, .. } => {
            let title = t("changes.discard_lines");
            actions = actions.child(danger_btn(
                "confirm-line-discard",
                title.clone(),
                p,
                cx,
                Box::new(|a, _, cx| a.confirm_line_discard(cx)),
            ));
            let path = if diff.is_deleted_file { &diff.old_path } else { &diff.new_path };
            (title, app.tf("confirm.lines", &[("count", &lines.len().to_string()), ("path", path)]))
        }
        ActiveModal::UnsavedCompare { path, .. } => {
            actions = actions.child(danger_btn(
                "discard-compare",
                t("confirm.drop_edits"),
                p,
                cx,
                Box::new(|a, _, cx| a.discard_compare_edits(cx)),
            ));
            (t("confirm.drop_edits"), app.tf("confirm.unsaved_compare", &[("path", &path)]))
        }
        _ => unreachable!(),
    };
    actions = actions.child(secondary_btn(
        "m-cancel",
        t("common.cancel"),
        p,
        cx,
        Box::new(|a, _, cx| a.close_inspector_modal(cx)),
    ));
    (title, 480.0, div().flex().flex_col().gap(px(14.0)).child(body).child(actions).into_any_element())
}
