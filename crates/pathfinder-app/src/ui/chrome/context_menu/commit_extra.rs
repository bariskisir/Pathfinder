use super::{CtxEntry, citem};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn append_rewrite_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    hash: &str,
    short_hash: &str,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let (h_em, sh_em) = (hash.to_string(), short_hash.to_string());
    let (h_ea, sh_ea) = (hash.to_string(), short_hash.to_string());
    let (h_sqp, sh_sqp) = (hash.to_string(), short_hash.to_string());
    let (h_sqh, sh_sqh) = (hash.to_string(), short_hash.to_string());
    let (h_put, sh_put) = (hash.to_string(), short_hash.to_string());

    out.extend([
        citem(
            "cm-edit-msg",
            t("ctx.commit.edit_message"),
            false,
            Box::new(move |a, w, cx| {
                a.open_edit_commit_message_modal(h_em.clone(), sh_em.clone(), w, cx);
            }),
        ),
        citem(
            "cm-edit-author",
            t("ctx.commit.edit_author"),
            false,
            Box::new(move |a, w, cx| {
                a.open_edit_commit_author_modal(h_ea.clone(), sh_ea.clone(), w, cx);
            }),
        ),
        citem(
            "cm-squash-parent",
            t("ctx.commit.squash_parent"),
            false,
            Box::new(move |a, w, cx| {
                a.open_squash_commit_modal(h_sqp.clone(), sh_sqp.clone(), false, w, cx);
            }),
        ),
        citem(
            "cm-squash-head",
            t("ctx.commit.squash_to_head"),
            false,
            Box::new(move |a, w, cx| {
                a.open_squash_commit_modal(h_sqh.clone(), sh_sqh.clone(), true, w, cx);
            }),
        ),
        citem(
            "cm-push-upto",
            t("ctx.commit.push_upto"),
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
    ]);
}

pub(super) fn append_tail_entries(
    out: &mut Vec<CtxEntry>,
    app: &PathFinderApp,
    hash: String,
    subject: String,
) {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let h_nt = hash.clone();
    let h_cmp = hash.clone();
    let h_arc = hash.clone();
    let h_sha = hash;
    let s_use = subject.clone();
    let s_msg = subject;

    out.extend([
        CtxEntry::Separator,
        citem(
            "cm-use-msg",
            t("ctx.commit.use_message"),
            false,
            Box::new(move |a, w, cx| a.use_commit_message_for_commit(s_use.clone(), w, cx)),
        ),
        citem(
            "cm-nt",
            t("ctx.commit.edit_note"),
            false,
            Box::new(move |a, w, cx| {
                a.open_notes_manager(Some(h_nt.clone()), String::new(), w, cx);
            }),
        ),
        citem(
            "cm-cmp",
            t("ctx.commit.compare_head"),
            false,
            Box::new(move |a, _, cx| a.run_compare_refs(h_cmp.clone(), "HEAD".into(), cx)),
        ),
        citem(
            "cm-arc",
            t("menu.local.archive"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateArchive,
                    ("Ref", &h_arc),
                    ("Output", "archive.zip"),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        CtxEntry::Separator,
        citem(
            "cm-csha",
            t("ctx.commit.copy_sha"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(h_sha.clone()));
                let msg = a.tf("toast.copied", &[("value", &h_sha)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem(
            "cm-cmsg",
            t("ctx.commit.copy_message"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(s_msg.clone()));
                let msg = a.t("toast.copied_commit_msg").to_string();
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]);
}
