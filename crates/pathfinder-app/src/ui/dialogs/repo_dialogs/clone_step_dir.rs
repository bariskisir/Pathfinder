use crate::state::{ActiveModal, CloneWizardState, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, modal_path_field};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::CloneDestStatus;
use std::path::Path;

pub(super) fn render_step_local_dir(
    app: &mut PathFinderApp,
    state: &CloneWizardState,
    resolved_dest: &Path,
    dest_status: CloneDestStatus,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let err_fg = color_to_hsla(p.error_fg);
    let warn_fg = color_to_hsla(p.git_modified);

    let groups = app.settings.repo_groups.clone();
    let active_group = state.target_group.clone();
    let validation_banner: Option<(gpui_kit::Hsla, String)> = match dest_status {
        CloneDestStatus::Ready => None,
        CloneDestStatus::ExistingGitRepo => Some((err_fg, t("clone.err_existing_git_repo"))),
        CloneDestStatus::NonEmptyDir => Some((warn_fg, t("clone.err_non_empty_dir"))),
        CloneDestStatus::InvalidPath => Some((warn_fg, t("clone.err_select_dest"))),
    };

    let mut grp_row = div().flex().flex_wrap().items_center().gap(px(4.0));
    for (i, g) in groups.iter().enumerate() {
        let on = g.name == active_group;
        let gname = g.name.clone();
        grp_row = grp_row.child(
            div()
                .id(SharedString::from(format!("clone-grp-{i}")))
                .px(px(7.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .bg(if on { accent } else { widget_bg })
                .text_color(if on { accent_fg } else { muted })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let ActiveModal::CloneRepo(st) = &mut this.modal {
                        st.target_group = gname.clone();
                    }
                    cx.notify();
                }))
                .child(g.name.clone()),
        );
    }

    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(9.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(t("clone.step_local_dir")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("clone.step_local_dir_desc")),
                ),
        )
        .child(modal_path_field(
            t("clone.parent_dir"),
            &app.modal_input_2,
            "clone-browse-dest",
            t("common.browse"),
            p,
            cx,
            Box::new(|a, w, cx| {
                let inp = a.modal_input_2.clone();
                a.pick_folder_into_input(inp, "clone.parent_dir", true, w, cx);
            }),
        ))
        .child(modal_field(t("clone.dir_name"), &app.modal_input_3, muted))
        .child(
            div()
                .p(px(7.0))
                .rounded(px(4.0))
                .bg(btn_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("clone.clone_into")),
                )
                .child(
                    div()
                        .text_xs()
                        .font_family("Consolas")
                        .text_color(fg)
                        .child(resolved_dest.display().to_string()),
                ),
        )
        .when_some(validation_banner, |el, (col, msg)| {
            el.child(div().text_xs().text_color(col).child(msg))
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("clone.repo_group")),
                )
                .child(grp_row),
        )
        .into_any_element()
}
