use crate::state::{FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{CommitEntry, CommitFileChange, CommitSignatureInfo};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_commit_files_column(
    selected_hash: Option<&str>,
    selected_commit: Option<CommitEntry>,
    commit_sig: Option<CommitSignatureInfo>,
    commit_note: Option<String>,
    commit_files: &[CommitFileChange],
    selected_file_idx: usize,
    scroll_handle: ScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut files_col = div()
        .id("lg-commit-files")
        .debug_selector(|| "lg-commit-files".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll_handle)
        .bg(color_to_hsla(p.sidebar_bg))
        .p(px(8.0))
        .pr(px(14.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                this.focus_pane(FocusedPane::CommitFiles, window, cx);
                cx.notify();
            }),
        );

    if let Some(cm) = selected_commit {
        let sig_badge = commit_sig.and_then(|s| match s.status_code.as_str() {
            "G" => Some(cat.tf("log.sig_valid", &[("signer", &s.signer)])),
            "U" => Some(cat.tf("log.sig_untrusted", &[("signer", &s.signer)])),
            "B" => Some(cat.t("log.sig_bad").to_string()),
            _ => None,
        });

        files_col = files_col
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(cm.subject),
            )
            .child(div().text_xs().text_color(muted).child(format!(
                "{} <{}> · {}",
                cm.author_name, cm.author_email, cm.hash
            )))
            .when_some(sig_badge, |el, badge| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(color_to_hsla(p.git_added))
                        .child(badge),
                )
            })
            .when_some(commit_note, |el, note| {
                el.child(
                    div()
                        .p(px(4.0))
                        .rounded(px(3.0))
                        .bg(color_to_hsla(p.widget_bg))
                        .text_xs()
                        .text_color(fg)
                        .child(format!("{}: {note}", cat.t("journal.note"))),
                )
            })
            .when(!cm.body.is_empty(), |el| {
                el.child(div().text_xs().text_color(muted).child(cm.body))
            })
            .child(div().h(px(1.0)).w_full().my(px(4.0)).bg(border))
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child(format!(
                        "{} ({})",
                        cat.t("log.changed_files"),
                        commit_files.len()
                    )),
            );

        const MAX_RENDERED_COMMIT_FILES: usize = 500;
        for (i, f) in commit_files
            .iter()
            .take(MAX_RENDERED_COMMIT_FILES)
            .enumerate()
        {
            let is_fsel = i == selected_file_idx;
            files_col = files_col.child(
                div()
                    .id(SharedString::from(format!("lg-cf-{i}")))
                    .debug_selector(move || format!("lg-cf-{i}"))
                    .px(px(4.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .text_xs()
                    .bg(if is_fsel {
                        sel_bg
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .text_color(if is_fsel { sel_fg } else { fg })
                    .hover(move |s| if is_fsel { s.bg(sel_bg) } else { s.bg(hover) })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.focus_pane(FocusedPane::CommitFiles, window, cx);
                        this.select_commit_file_async(i, cx);
                    }))
                    .child(
                        div()
                            .w(px(16.0))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(if is_fsel { sel_fg } else { accent })
                            .child(f.status.short_badge()),
                    )
                    .child(f.path.clone()),
            );
        }
        if commit_files.len() > MAX_RENDERED_COMMIT_FILES {
            let total_s = commit_files.len().to_string();
            let shown_s = MAX_RENDERED_COMMIT_FILES.to_string();
            files_col = files_col.child(
                div()
                    .px(px(4.0))
                    .py(px(4.0))
                    .text_xs()
                    .text_color(muted)
                    .child(cat.tf(
                        "log.files_truncated",
                        &[("shown", &shown_s), ("total", &total_s)],
                    )),
            );
        }
    } else if selected_hash.is_some() {
        files_col = files_col.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(cat.t("log.loading_details").to_string()),
        );
    }

    div()
        .id("lg-commit-files-wrap")
        .relative()
        .size_full()
        .overflow_hidden()
        .child(files_col)
        .vertical_scrollbar(&scroll_handle)
}
