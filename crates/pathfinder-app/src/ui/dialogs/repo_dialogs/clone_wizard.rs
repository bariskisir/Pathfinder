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
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hover = color_to_hsla(p.list_hover_bg);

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

    let step_item = |id: &'static str, num: &'static str, lbl: String, target: CloneStep| {
        let active = step == target;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(8.0))
            .py(px(6.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .text_xs()
            .bg(if active {
                accent
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(if active { accent_fg } else { fg })
            .font_weight(if active {
                gpui_kit::FontWeight::SEMIBOLD
            } else {
                gpui_kit::FontWeight::NORMAL
            })
            .hover(move |s| if active { s.bg(accent) } else { s.bg(hover) })
            .on_click(cx.listener(move |this, _, w, cx| {
                this.set_clone_wizard_step(target, w, cx);
            }))
            .child(format!("{num}. {lbl}"))
    };

    let steps_rail = div()
        .w(px(155.0))
        .flex_shrink_0()
        .pr(px(10.0))
        .border_r_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .px(px(8.0))
                .pb(px(4.0))
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(muted)
                .child(t("clone.steps")),
        )
        .child(step_item(
            "clone-step-repo",
            "1",
            t("clone.step_repo"),
            CloneStep::Repository,
        ))
        .child(step_item(
            "clone-step-opts",
            "2",
            t("clone.step_selection"),
            CloneStep::Selection,
        ))
        .child(step_item(
            "clone-step-dir",
            "3",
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
        660.0,
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .min_h(px(230.0))
                    .child(steps_rail)
                    .child(step_body),
            )
            .child(footer)
            .into_any_element(),
    )
}
