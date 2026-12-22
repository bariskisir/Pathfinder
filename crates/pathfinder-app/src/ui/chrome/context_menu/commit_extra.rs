use super::{CtxEntry, citem_ext};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn append_rewrite_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    hash: &str,
    short_hash: &str,
    selected_hashes: &[String],
    mod_key: &str,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let is_multi = selected_hashes.len() >= 2;
    let single_only = !is_multi;

    let h_mod = hash.to_string();
    let h_spl = hash.to_string();
    let sh_mod = short_hash.to_string();
    let sh_spl = short_hash.to_string();
    let sel_sq = selected_hashes.to_vec();
    let (h_em, sh_em) = (hash.to_string(), short_hash.to_string());
    let (h_ea, sh_ea) = (hash.to_string(), short_hash.to_string());
    let h_ir = hash.to_string();
    let h_cmp_head = hash.to_string();
    let sel_cmp_pair = selected_hashes.to_vec();
    let is_two = selected_hashes.len() == 2;

    out.extend([
        citem_ext(
            "cm-modify",
            t("ctx.commit.modify"),
            "",
            single_only,
            false,
            Box::new(move |a, _, cx| {
                a.open_modify_or_split_commit_modal(
                    h_mod.clone(),
                    sh_mod.clone(),
                    String::new(),
                    false,
                    cx,
                );
            }),
        ),
        citem_ext(
            "cm-split",
            t("ctx.commit.split"),
            "",
            single_only,
            false,
            Box::new(move |a, _, cx| {
                a.open_modify_or_split_commit_modal(
                    h_spl.clone(),
                    sh_spl.clone(),
                    String::new(),
                    true,
                    cx,
                );
            }),
        ),
        citem_ext(
            "cm-squash-sel",
            t("ctx.commit.squash"),
            format!("{mod_key}+J"),
            is_multi,
            false,
            Box::new(move |a, w, cx| {
                a.open_squash_selected_commits_modal(sel_sq.clone(), w, cx);
            }),
        ),
        citem_ext(
            "cm-edit-msg",
            t("ctx.commit.edit_message"),
            "F2",
            single_only,
            false,
            Box::new(move |a, w, cx| {
                a.open_edit_commit_message_modal(h_em.clone(), sh_em.clone(), w, cx);
            }),
        ),
        citem_ext(
            "cm-edit-author",
            t("ctx.commit.edit_author"),
            "",
            single_only,
            false,
            Box::new(move |a, w, cx| {
                a.open_edit_commit_author_modal(h_ea.clone(), sh_ea.clone(), w, cx);
            }),
        ),
        citem_ext(
            "cm-ir",
            t("ctx.commit.interactive_rebase_from"),
            "",
            single_only,
            false,
            Box::new(move |a, _, cx| a.open_interactive_rebase(h_ir.clone(), cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "cm-cmp-head",
            t("ctx.commit.compare_head"),
            "",
            single_only,
            false,
            Box::new(move |a, _, cx| a.compare_commit_with_head(h_cmp_head.clone(), cx)),
        ),
        citem_ext(
            "cm-cmp-sel",
            t("ctx.commit.compare_selected"),
            "",
            is_two,
            false,
            Box::new(move |a, _, cx| a.compare_selected_commits_pair(sel_cmp_pair.clone(), cx)),
        ),
    ]);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn append_tail_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    hash: String,
    short_hash: String,
    subject: String,
    selected_hashes: Vec<String>,
    can_push_upto: bool,
    mod_key: &str,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let is_multi = selected_hashes.len() >= 2;
    let single_only = !is_multi;

    let (h_put, sh_put) = (hash.clone(), short_hash);
    let s_use = subject.clone();
    let s_msg = subject;
    let sel_msg = selected_hashes.clone();
    let sel_id = selected_hashes;
    let h_sha = hash;

    out.extend([
        CtxEntry::Separator,
        citem_ext(
            "cm-push-upto",
            t("ctx.commit.push_upto"),
            "",
            can_push_upto,
            false,
            Box::new(move |a, w, cx| {
                let br = a
                    .active_tab()
                    .and_then(|t| t.status.branch.head_name.clone())
                    .unwrap_or_else(|| "main".into());
                let rem = a
                    .active_tab()
                    .and_then(|t| t.remotes.first().map(|r| r.name.clone()))
                    .unwrap_or_else(|| "origin".into());
                a.open_modal_with_defaults(
                    ActiveModal::PushUpToCommit {
                        hash: h_put.clone(),
                        short_hash: sh_put.clone(),
                        force_with_lease: false,
                    },
                    ("Remote", &rem),
                    ("Branch", &br),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        CtxEntry::Separator,
        citem_ext(
            "cm-use-msg",
            t("ctx.commit.use_message"),
            format!("{mod_key}+Shift+K"),
            single_only,
            false,
            Box::new(move |a, w, cx| a.use_commit_message_for_commit(s_use.clone(), w, cx)),
        ),
        citem_ext(
            "cm-cmsg",
            t("ctx.commit.copy_message"),
            "",
            true,
            false,
            Box::new(move |a, _, cx| {
                let text = if sel_msg.len() >= 2 {
                    let ordered = a.order_selected_commits_chronological(&sel_msg);
                    let msgs: Vec<String> = a
                        .active_tab()
                        .map(|tab| {
                            ordered
                                .iter()
                                .filter_map(|h| {
                                    tab.log_graph
                                        .iter()
                                        .chain(tab.journal.iter())
                                        .find(|r| &r.commit.hash == h)
                                        .map(|r| r.commit.subject.clone())
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if msgs.is_empty() {
                        s_msg.clone()
                    } else {
                        msgs.join("\n\n")
                    }
                } else {
                    s_msg.clone()
                };
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
                let msg = a.t("toast.copied_commit_msg").to_string();
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem_ext(
            "cm-csha",
            t("ctx.commit.copy_id"),
            "",
            true,
            false,
            Box::new(move |a, _, cx| {
                let text = if sel_id.len() >= 2 {
                    a.order_selected_commits_chronological(&sel_id).join("\n")
                } else {
                    h_sha.clone()
                };
                let toast_val = if sel_id.len() >= 2 {
                    format!("{} commits", sel_id.len())
                } else {
                    text.clone()
                };
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
                let msg = a.tf("toast.copied", &[("value", &toast_val)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]);
}
