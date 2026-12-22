use super::{MenuEntry, item};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn commit_rewrite_entries(app: &PathFinderApp, mod_key: &str) -> Vec<MenuEntry> {
    let t = |k: &str| app.catalog.t(k).to_string();
    vec![
        item(
            "modify-cmt",
            t("ctx.commit.modify"),
            "",
            Box::new(|a, w, cx| open_selected_commit_modal(a, "modify", w, cx)),
        ),
        item(
            "split-cmt",
            t("ctx.commit.split"),
            "",
            Box::new(|a, w, cx| open_selected_commit_modal(a, "split", w, cx)),
        ),
        item(
            "squash-cmt",
            t("menu.branch.squash"),
            format!("{mod_key}+J"),
            Box::new(|a, w, cx| open_selected_commit_modal(a, "squash", w, cx)),
        ),
        item(
            "edit-cmt-msg",
            t("menu.branch.edit_message"),
            "F2",
            Box::new(|a, w, cx| open_selected_commit_modal(a, "msg", w, cx)),
        ),
        item(
            "edit-cmt-author",
            t("menu.branch.edit_author"),
            "",
            Box::new(|a, w, cx| open_selected_commit_modal(a, "author", w, cx)),
        ),
        item(
            "irebase",
            t("menu.branch.irebase"),
            "",
            Box::new(|a, _, cx| {
                let base = a
                    .active_tab()
                    .and_then(|t| t.selected_commit_hash.as_deref().map(|h| format!("{h}^")))
                    .unwrap_or_else(|| a.default_interactive_rebase_base());
                a.open_interactive_rebase(base, cx);
            }),
        ),
        MenuEntry::Separator,
        item(
            "set-upstream",
            t("menu.branch.set_tracked"),
            "",
            Box::new(|a, w, cx| {
                let br = a
                    .active_tab()
                    .and_then(|t| {
                        t.selected_branch
                            .clone()
                            .or_else(|| t.status.branch.head_name.clone())
                    })
                    .unwrap_or_else(|| "main".into());
                let up = a
                    .active_tab()
                    .and_then(|t| t.status.branch.upstream.clone())
                    .unwrap_or_else(|| format!("origin/{br}"));
                a.open_modal_with_defaults(
                    ActiveModal::SetUpstream { branch: br },
                    ("Upstream", &up),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        item(
            "notes",
            t("menu.branch.notes"),
            "",
            Box::new(|a, w, cx| a.open_notes_manager(None, String::new(), w, cx)),
        ),
    ]
}

pub(super) fn open_selected_commit_modal(
    a: &mut PathFinderApp,
    kind: &'static str,
    w: &mut gpui_kit::Window,
    cx: &mut gpui_kit::Context<PathFinderApp>,
) {
    let Some(hash) = a.active_tab().and_then(|t| t.selected_commit_hash.clone()) else {
        let msg = a.t("toast.select_commit_first").to_string();
        a.notify_toast(ToastKind::Warning, msg, cx);
        return;
    };
    let short: String = hash.chars().take(7).collect();
    let subj = a
        .active_tab()
        .and_then(|t| {
            t.journal
                .iter()
                .map(|r| &r.commit)
                .chain(t.log_commits.iter())
                .find(|c| c.hash == hash)
                .map(|c| c.subject.clone())
        })
        .unwrap_or_else(|| short.clone());
    match kind {
        "cp" => {
            a.modal = ActiveModal::CherryPickOptions {
                hash,
                subject: subj,
                no_commit: false,
                append_sha: false,
            };
            cx.notify();
        }
        "rev" => {
            a.open_revert_commit_modal(hash, subj, cx);
        }
        "modify" => a.open_modify_or_split_commit_modal(hash, short, subj, false, cx),
        "split" => a.open_modify_or_split_commit_modal(hash, short, subj, true, cx),
        "squash" => {
            let selected = a
                .active_tab()
                .map(|t| t.selected_commit_hashes.clone())
                .unwrap_or_default();
            if selected.len() >= 2 {
                a.open_squash_selected_commits_modal(selected, w, cx);
            } else {
                a.open_squash_commit_modal(hash, short, false, w, cx);
            }
        }
        "msg" => a.open_edit_commit_message_modal(hash, short, w, cx),
        _ => a.open_modal_with_defaults(
            ActiveModal::EditCommitAuthor {
                hash,
                short_hash: short,
            },
            ("Author name", ""),
            ("Author email", ""),
            ("", ""),
            w,
            cx,
        ),
    }
}
