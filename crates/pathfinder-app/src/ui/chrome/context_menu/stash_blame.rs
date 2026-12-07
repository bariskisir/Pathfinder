use super::{CtxEntry, citem, truncate_str};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};

pub(super) fn build_stash_entries(
    app: &PathFinderApp,
    selector: String,
    message: String,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let (s_df, s_ap, s_po) = (selector.clone(), selector.clone(), selector.clone());
    let (s_br, s_ren, m_ren) = (selector.clone(), selector.clone(), message.clone());
    let (s_dr, m_dr) = (selector.clone(), message);

    vec![
        CtxEntry::Header(selector),
        CtxEntry::Separator,
        citem(
            "st-df",
            t("ctx.stash.preview"),
            false,
            Box::new(move |a, _, cx| a.preview_stash_diff(&s_df, cx)),
        ),
        citem(
            "st-ap",
            t("ctx.stash.apply"),
            false,
            Box::new(move |a, _, cx| a.apply_stash(&s_ap, cx)),
        ),
        citem(
            "st-po",
            t("ctx.stash.pop"),
            false,
            Box::new(move |a, _, cx| a.pop_stash(&s_po, cx)),
        ),
        citem(
            "st-br",
            t("ctx.stash.create_branch"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::StashBranch {
                        selector: s_br.clone(),
                    },
                    ("Branch name", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "st-ren",
            t("ctx.stash.rename"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RenameStash {
                        selector: s_ren.clone(),
                    },
                    ("Description", &m_ren),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        CtxEntry::Separator,
        citem(
            "st-dr",
            t("ctx.stash.drop"),
            true,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DropStashConfirm {
                    selector: s_dr.clone(),
                    message: m_dr.clone(),
                };
                cx.notify();
            }),
        ),
        citem(
            "st-clr",
            t("ctx.stash.clear_all"),
            true,
            Box::new(|a, _, cx| a.request_clear_all_stashes(cx)),
        ),
    ]
}

pub(super) fn build_blame_line_entries(
    app: &PathFinderApp,
    path: String,
    commit_hash: String,
    short_hash: String,
    summary: String,
    previous_commit: Option<String>,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let h_insp = commit_hash.clone();
    let h_log = commit_hash.clone();
    let h_sha = commit_hash;
    let s_msg = summary.clone();

    let mut out = vec![
        CtxEntry::Header(format!("{short_hash} · {}", truncate_str(&summary, 26))),
        CtxEntry::Separator,
        citem(
            "blm-insp",
            t("ctx.commit.inspect"),
            false,
            Box::new(move |a, _, cx| a.inspect_commit_popup(h_insp.clone(), cx)),
        ),
        citem(
            "blm-log",
            t("ctx.commit.reveal_log"),
            false,
            Box::new(move |a, _, cx| {
                a.close_special_view(cx);
                a.reveal_commit_in_log(h_log.clone(), cx);
            }),
        ),
    ];
    if let Some(prev) = previous_commit {
        let p_par = path;
        out.push(citem(
            "blm-parent",
            t("ctx.blame.parent"),
            false,
            Box::new(move |a, _, cx| {
                a.open_blame(Some(p_par.clone()), Some(prev.clone()), cx);
            }),
        ));
    }
    out.extend([
        CtxEntry::Separator,
        citem(
            "blm-csha",
            t("ctx.commit.copy_sha"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(h_sha.clone()));
                let msg = a.tf("toast.copied", &[("value", &h_sha)]);
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
        citem(
            "blm-cmsg",
            t("ctx.commit.copy_message"),
            false,
            Box::new(move |a, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(s_msg.clone()));
                let msg = a.t("toast.copied_commit_msg").to_string();
                a.notify_toast(ToastKind::Info, msg, cx);
            }),
        ),
    ]);
    out
}
