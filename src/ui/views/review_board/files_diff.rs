use super::files_comments::render_inline_comments_strip;
use crate::foundation::{DiffViewMode, PathFinderPalette};
use crate::git::DiffScope;
use crate::review::{PullRequestDetail, PullRequestFile, ReviewComment, parse_pr_file_patch};
use crate::state::{PathFinderApp, ReviewBoardState};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, truncate_header_path};
use crate::ui::working_tree::changes::underlined_toggle;
use crate::ui::working_tree::{PaneTabSpec, render_diff_body, render_pane_tab_header};
use gpui_kit::{Context, FontWeight, IntoElement, ParentElement, Styled, div, px, rems};
use std::collections::HashSet;

pub(super) fn render_diff_pane(
    app: &mut PathFinderApp,
    state: &ReviewBoardState,
    detail: &PullRequestDetail,
    selected_file: &PullRequestFile,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let parsed_diff = parse_pr_file_patch(selected_file);
    let diff_mode = app.settings.diff_mode;
    let word_wrap = app.settings.diff_word_wrap;
    let default_line = parsed_diff
        .as_ref()
        .and_then(|d| d.hunks.first())
        .and_then(|h| h.lines.iter().find_map(|l| l.new_lineno.or(l.old_lineno)))
        .unwrap_or(1);
    let file_path_btn = selected_file.filename.clone();

    let right_controls = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(3.0))
                .pr(px(4.0))
                .text_size(rems(0.6875))
                .font_weight(FontWeight::SEMIBOLD)
                .child(div().text_color(color_to_hsla(p.git_added)).child(format!("+{}", selected_file.additions)))
                .child(
                    div().text_color(color_to_hsla(p.git_deleted)).child(format!("-{}", selected_file.deletions)),
                ),
        )
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(underlined_toggle(
            "rb-diff-unified",
            t("changes.unified"),
            diff_mode == DiffViewMode::Unified,
            p,
            cx,
            Box::new(|a, cx| a.toggle_diff_view_mode(DiffViewMode::Unified, cx)),
        ))
        .child(underlined_toggle(
            "rb-diff-split",
            t("changes.side_by_side"),
            diff_mode == DiffViewMode::Split,
            p,
            cx,
            Box::new(|a, cx| a.toggle_diff_view_mode(DiffViewMode::Split, cx)),
        ))
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(underlined_toggle(
            "rb-diff-wrap",
            t("changes.word_wrap"),
            word_wrap,
            p,
            cx,
            Box::new(PathFinderApp::toggle_diff_word_wrap),
        ))
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(pill_btn(
            "rb-add-inline-btn".into(),
            t("review.add_line_comment"),
            accent,
            accent_fg,
            cx.listener(move |this, _, w, cx| {
                this.open_inline_comment_draft(
                    file_path_btn.clone(),
                    default_line,
                    "RIGHT".to_string(),
                    None,
                    w,
                    cx,
                );
            }),
        ))
        .into_any_element();

    let header = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "rb-diff-tab",
            label: truncate_header_path(&selected_file.filename, 64),
            active: true,
            on_select: None,
            on_close: None,
        }],
        false,
        Some(right_controls),
        p,
        cx,
    );

    let empty_sel = HashSet::new();
    let diff_body = if let Some(ref fd) = parsed_diff {
        render_diff_body(
            Some(fd),
            &DiffScope::WorkingTreeVsHead,
            diff_mode,
            &empty_sel,
            p,
            &cat,
            false,
            app.review_ui.diff_vlist_scroll.clone(),
            cx,
        )
        .into_any_element()
    } else {
        div()
            .flex_1()
            .size_full()
            .p(px(16.0))
            .text_xs()
            .text_color(muted)
            .child(t("review.no_diff_preview"))
            .into_any_element()
    };

    let file_comments: Vec<&ReviewComment> = detail
        .review_comments
        .iter()
        .filter(|c| c.path.as_deref() == Some(selected_file.filename.as_str()))
        .collect();
    let draft_for_file = state.inline_draft.as_ref().filter(|d| d.path == selected_file.filename);
    let show_comments_strip = !file_comments.is_empty() || draft_for_file.is_some();

    let mut out = div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(header)
        .child(div().flex_1().min_h(px(0.0)).w_full().flex().flex_col().overflow_hidden().child(diff_body));

    if show_comments_strip {
        out = out.child(render_inline_comments_strip(
            app,
            detail.summary.number,
            &selected_file.filename,
            &file_comments,
            draft_for_file,
            p,
            cx,
        ));
    }

    out
}
