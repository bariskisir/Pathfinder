use super::clone_footer::render_clone_footer;
use super::clone_step_dir::render_step_local_dir;
use super::clone_step_repo::render_step_repo;
use super::clone_step_selection::render_step_selection;
use crate::state::{CloneStep, CloneWizardState, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{derive_repo_dir_name, validate_clone_destination};
use std::path::PathBuf;

pub(super) fn render_clone_repo(
    app: &mut PathFinderApp,
    state: CloneWizardState,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let panel_bg = color_to_hsla(p.panel_bg);
    let hover = color_to_hsla(p.list_hover_bg);
    let ctrl_radius = px(f32::from(p.control_radius_px));

    let step = state.step;
    let live_m1 = app.modal_input_1.read(cx).value().trim().to_string();
    let live_m2 = app.modal_input_2.read(cx).value().trim().to_string();
    let live_m3 = app.modal_input_3.read(cx).value().trim().to_string();

    let effective_url = if step == CloneStep::Repository {
        live_m1
    } else {
        state.url.clone()
    };
    let effective_parent = if step == CloneStep::LocalDirectory {
        live_m2
    } else {
        state.parent_dir.clone()
    };
    let effective_dir_name = if step == CloneStep::LocalDirectory {
        if live_m3.is_empty() && state.dir_name_auto {
            derive_repo_dir_name(&effective_url)
        } else {
            live_m3
        }
    } else if state.dir_name.is_empty() || state.dir_name_auto {
        derive_repo_dir_name(&effective_url)
    } else {
        state.dir_name.clone()
    };

    let resolved_dest = if effective_parent.is_empty() {
        PathBuf::from(&effective_dir_name)
    } else if effective_dir_name.is_empty() {
        PathBuf::from(&effective_parent)
    } else {
        PathBuf::from(&effective_parent).join(&effective_dir_name)
    };
    let dest_status = validate_clone_destination(&resolved_dest);

    let (step_title, step_desc) = match step {
        CloneStep::Repository => (t("clone.step_repo"), t("clone.step_repo_desc")),
        CloneStep::Selection => (t("clone.step_selection"), t("clone.step_selection_desc")),
        CloneStep::LocalDirectory => (t("clone.step_local_dir"), t("clone.step_local_dir_desc")),
    };

    let step_item = |id: &'static str, lbl: String, target: CloneStep| {
        let active = step == target;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(8.0))
            .py(px(5.0))
            .rounded(ctrl_radius)
            .cursor_pointer()
            .text_xs()
            .text_color(if active { fg } else { muted })
            .font_weight(if active {
                gpui_kit::FontWeight::SEMIBOLD
            } else {
                gpui_kit::FontWeight::NORMAL
            })
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, w, cx| {
                this.set_clone_wizard_step(target, w, cx);
            }))
            .child(if active { format!("› {lbl}") } else { lbl })
    };

    let steps_rail = div()
        .w(px(140.0))
        .flex_shrink_0()
        .p(px(10.0))
        .bg(sidebar_bg)
        .border_r_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(step_item(
            "clone-step-repo",
            t("clone.step_repo"),
            CloneStep::Repository,
        ))
        .child(step_item(
            "clone-step-opts",
            t("clone.step_selection"),
            CloneStep::Selection,
        ))
        .child(step_item(
            "clone-step-dir",
            t("clone.step_local_dir"),
            CloneStep::LocalDirectory,
        ));

    let step_body = match step {
        CloneStep::Repository => render_step_repo(app, &state, p, cx),
        CloneStep::Selection => render_step_selection(app, &state, p, cx),
        CloneStep::LocalDirectory => {
            render_step_local_dir(app, &state, &resolved_dest, dest_status, p, cx)
        }
    };

    let footer = render_clone_footer(step, &cat, p, cx);

    (
        t("dialog.clone_title"),
        680.0,
        div()
            .w_full()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .pb(px(10.0))
                    .border_b_1()
                    .border_color(border)
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(step_title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .whitespace_normal()
                            .child(step_desc),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .min_h(px(230.0))
                    .flex()
                    .child(steps_rail)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .p(px(14.0))
                            .bg(panel_bg)
                            .flex()
                            .flex_col()
                            .child(step_body),
                    ),
            )
            .child(div().pt(px(4.0)).child(footer))
            .into_any_element(),
    )
}
