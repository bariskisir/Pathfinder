use super::{CtxEntry, citem_ext, commit_extra};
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
    let mod_key = if pathfinder_core::current_platform() == pathfinder_core::PlatformKind::MacOs {
        "Cmd"
    } else {
        "Ctrl"
    };

    let (selected_hashes, is_on_current_journal, is_unpushed) = app
        .active_tab()
        .map(|tab| {
            let sel = tab.selected_commit_hashes.clone();
            let journal_pos = tab.journal.iter().position(|r| r.commit.hash == hash);
            let on_journal = journal_pos.is_some();
            let unpushed = tab.status.branch.ahead > 0
                && journal_pos.is_some_and(|pos| pos < tab.status.branch.ahead);
            (sel, on_journal, unpushed)
        })
        .unwrap_or_default();

    let is_multi = selected_hashes.len() >= 2;
    let single_only = !is_multi;
    let can_merge_rebase = single_only && !is_on_current_journal;

    let (h_log, h_mg, h_rb) = (hash.clone(), hash.clone(), hash.clone());
    let (h_cp, s_cp, sel_cp) = (hash.clone(), subject.clone(), selected_hashes.clone());
    let (h_rv, s_rv, sel_rv) = (hash.clone(), subject.clone(), selected_hashes.clone());
    let (h_br, h_tag) = (hash.clone(), hash.clone());
    let (h_rst, sh_rst, h_rsta) = (hash.clone(), short_hash.clone(), hash.clone());

    let mut out = vec![
        citem_ext(
            "cm-log",
            t("ctx.commit.log"),
            format!("{mod_key}+L"),
            single_only,
            false,
            Box::new(move |a, _, cx| a.reveal_commit_in_log(h_log.clone(), cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "cm-mg",
            t("ctx.commit.merge"),
            format!("{mod_key}+M"),
            can_merge_rebase,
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
        citem_ext(
            "cm-cp",
            t("ctx.commit.cherry_pick"),
            format!("{mod_key}+Shift+M"),
            true,
            false,
            Box::new(move |a, _, cx| {
                if sel_cp.len() >= 2 {
                    a.cherry_pick_commits_async(sel_cp.clone(), cx);
                } else {
                    a.modal = ActiveModal::CherryPickOptions {
                        hash: h_cp.clone(),
                        subject: s_cp.clone(),
                        no_commit: false,
                        append_sha: false,
                    };
                    cx.notify();
                }
            }),
        ),
        citem_ext(
            "cm-rv",
            t("ctx.commit.revert"),
            format!("{mod_key}+Alt+M"),
            true,
            false,
            Box::new(move |a, _, cx| {
                if sel_rv.len() >= 2 {
                    a.revert_commits_async(sel_rv.clone(), cx);
                } else {
                    a.modal = ActiveModal::RevertOptions {
                        hash: h_rv.clone(),
                        subject: s_rv.clone(),
                        no_commit: false,
                    };
                    cx.notify();
                }
            }),
        ),
        citem_ext(
            "cm-rb",
            t("ctx.commit.rebase"),
            format!("{mod_key}+D"),
            can_merge_rebase,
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
        CtxEntry::Separator,
    ];

    commit_extra::append_rewrite_entries(
        &mut out,
        app,
        &hash,
        &short_hash,
        &selected_hashes,
        mod_key,
    );

    out.extend([
        CtxEntry::Separator,
        citem_ext(
            "cm-br",
            t("ctx.commit.add_branch"),
            "F7",
            single_only,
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
        citem_ext(
            "cm-tag",
            t("ctx.commit.add_tag"),
            "Shift+F7",
            single_only,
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
        citem_ext(
            "cm-rst",
            t("ctx.commit.reset"),
            format!("{mod_key}+R"),
            single_only,
            false,
            Box::new(move |a, _, cx| {
                a.confirm_reset_commit(h_rst.clone(), sh_rst.clone(), cx);
            }),
        ),
        citem_ext(
            "cm-rst-adv",
            t("ctx.commit.reset_advanced"),
            format!("{mod_key}+Shift+R"),
            single_only,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::ResetToRef {
                        target: h_rsta.clone(),
                        mode: ResetMode::Mixed,
                    },
                    ("Ref", &h_rsta),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
    ]);

    commit_extra::append_tail_entries(
        &mut out,
        app,
        hash,
        short_hash,
        subject,
        selected_hashes,
        single_only && is_unpushed,
        mod_key,
    );
    out
}
