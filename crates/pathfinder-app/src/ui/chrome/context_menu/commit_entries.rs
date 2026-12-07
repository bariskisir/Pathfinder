use super::{CtxEntry, citem, commit_extra, truncate_str};
use crate::state::{ActiveModal, PathFinderApp};
use pathfinder_git::ResetMode;

pub(super) fn build_commit_entries(
    app: &PathFinderApp,
    hash: String,
    short_hash: String,
    subject: String,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let selected_hashes = app
        .active_tab()
        .map(|tab| tab.selected_commit_hashes.clone())
        .unwrap_or_default();
    let is_multi = selected_hashes.len() >= 2;
    let count_s = selected_hashes.len().to_string();

    let (h_insp, h_log, h_co) = (hash.clone(), hash.clone(), hash.clone());
    let (h_mg, h_rb, h_ff) = (hash.clone(), hash.clone(), hash.clone());
    let (h_br, h_tag, h_cp) = (hash.clone(), hash.clone(), hash.clone());
    let (h_rv, h_ir, h_rst) = (hash.clone(), hash.clone(), hash.clone());
    let (s_cp, s_rv) = (subject.clone(), subject.clone());

    let mut out = vec![
        CtxEntry::Header(if is_multi {
            cat.tf("ctx.commit.selected_count", &[("count", &count_s)])
        } else {
            format!("{short_hash} · {}", truncate_str(&subject, 26))
        }),
        CtxEntry::Separator,
    ];
    if is_multi {
        let sel_sq = selected_hashes;
        out.push(citem(
            "cm-squash-sel",
            cat.tf("ctx.commit.squash_selected", &[("count", &count_s)]),
            false,
            Box::new(move |a, w, cx| {
                a.open_squash_selected_commits_modal(sel_sq.clone(), w, cx);
            }),
        ));
        out.push(CtxEntry::Separator);
    }
    out.extend([
        citem(
            "cm-insp",
            t("ctx.commit.inspect"),
            false,
            Box::new(move |a, _, cx| a.inspect_commit_popup(h_insp.clone(), cx)),
        ),
        citem(
            "cm-log",
            t("ctx.commit.reveal_log"),
            false,
            Box::new(move |a, _, cx| a.reveal_commit_in_log(h_log.clone(), cx)),
        ),
        CtxEntry::Separator,
        citem(
            "cm-co",
            t("ctx.commit.checkout"),
            false,
            Box::new(move |a, _, cx| a.checkout_ref(&h_co, cx)),
        ),
        citem(
            "cm-mg",
            t("menu.branch.merge"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::MergeBranch {
                        mode: pathfinder_git::MergeMode::Default,
                        no_commit: false,
                    },
                    ("Branch", &h_mg),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "cm-rb",
            t("menu.branch.rebase"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RebaseBranch {
                        autostash: true,
                        rebase_merges: false,
                    },
                    ("Onto", &h_rb),
                    ("Upstream", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "cm-ff",
            t("menu.branch.ff_merge"),
            false,
            Box::new(move |a, _, cx| a.fast_forward_merge_ref(h_ff.clone(), cx)),
        ),
        citem(
            "cm-br",
            t("ctx.commit.create_branch"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateBranch,
                    ("Branch", ""),
                    ("Start", &h_br),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "cm-tag",
            t("ctx.commit.add_tag"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::CreateTag {
                        target: Some(h_tag.clone()),
                        annotated: true,
                        gpg_sign: false,
                    },
                    ("Tag", ""),
                    ("Message", ""),
                    ("Target", &h_tag),
                    w,
                    cx,
                );
            }),
        ),
        CtxEntry::Separator,
        citem(
            "cm-cp",
            t("ctx.commit.cherry_pick"),
            false,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::CherryPickOptions {
                    hash: h_cp.clone(),
                    subject: s_cp.clone(),
                    no_commit: false,
                    append_sha: false,
                };
                cx.notify();
            }),
        ),
        citem(
            "cm-rv",
            t("ctx.commit.revert"),
            false,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::RevertOptions {
                    hash: h_rv.clone(),
                    subject: s_rv.clone(),
                    no_commit: false,
                };
                cx.notify();
            }),
        ),
        citem(
            "cm-ir",
            t("ctx.commit.interactive_rebase"),
            false,
            Box::new(move |a, _, cx| a.open_interactive_rebase(h_ir.clone(), cx)),
        ),
    ]);

    commit_extra::append_rewrite_entries(&mut out, app, &hash, &short_hash);

    out.push(citem(
        "cm-rst",
        t("ctx.commit.reset_to"),
        true,
        Box::new(move |a, w, cx| {
            a.open_modal_with_defaults(
                ActiveModal::ResetToRef {
                    target: h_rst.clone(),
                    mode: ResetMode::Mixed,
                },
                ("Ref", &h_rst),
                ("", ""),
                ("", ""),
                w,
                cx,
            );
        }),
    ));

    commit_extra::append_tail_entries(&mut out, app, hash, subject);
    out
}
