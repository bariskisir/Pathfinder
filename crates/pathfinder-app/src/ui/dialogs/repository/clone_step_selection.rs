use crate::state::{ActiveModal, CloneWizardState, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_step_selection(
    app: &mut PathFinderApp,
    state: &CloneWizardState,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let widget_bg = color_to_hsla(p.widget_bg);

    let fetch_all = state.fetch_all_heads_and_tags;
    let inc_sub = state.include_submodules;
    let shallow = state.shallow_clone;
    let partial = state.partial_clone;
    let discovered = state.discovered_branches.clone();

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
                        .child(t("clone.step_selection")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("clone.step_selection_desc")),
                ),
        )
        .child(modal_field(
            t("clone.checkout_branch"),
            &app.modal_input_2,
            muted,
        ))
        .when(!discovered.is_empty(), |el| {
            let mut pills = div().flex().flex_wrap().gap(px(4.0));
            for (i, br) in discovered.iter().take(10).enumerate() {
                let br_val = br.clone();
                pills = pills.child(
                    div()
                        .id(SharedString::from(format!("clone-br-pill-{i}")))
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(widget_bg)
                        .border_1()
                        .border_color(border)
                        .text_xs()
                        .text_color(accent)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.modal_input_2.update(cx, |s, cx| {
                                s.set_value(br_val.clone(), w, cx);
                            });
                            if let ActiveModal::CloneRepo(st) = &mut this.modal {
                                st.branch = br_val.clone();
                            }
                            cx.notify();
                        }))
                        .child(br.clone()),
                );
            }
            el.child(pills)
        })
        .child(
            div()
                .id("clone-opt-all-heads")
                .debug_selector(|| "clone-opt-all-heads".to_string())
                .cursor_pointer()
                .text_xs()
                .text_color(fg)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let ActiveModal::CloneRepo(st) = &mut this.modal {
                        st.fetch_all_heads_and_tags = !fetch_all;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} {}",
                    if fetch_all { "☑" } else { "☐" },
                    t("clone.fetch_all_heads")
                )),
        )
        .child(
            div()
                .id("clone-opt-submodules")
                .debug_selector(|| "clone-opt-submodules".to_string())
                .cursor_pointer()
                .text_xs()
                .text_color(fg)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let ActiveModal::CloneRepo(st) = &mut this.modal {
                        st.include_submodules = !inc_sub;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} {}",
                    if inc_sub { "☑" } else { "☐" },
                    t("clone.include_submodules")
                )),
        )
        .child(
            div()
                .id("clone-opt-shallow")
                .debug_selector(|| "clone-opt-shallow".to_string())
                .cursor_pointer()
                .text_xs()
                .text_color(fg)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let ActiveModal::CloneRepo(st) = &mut this.modal {
                        st.shallow_clone = !shallow;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} {}",
                    if shallow { "☑" } else { "☐" },
                    t("clone.shallow_clone")
                )),
        )
        .when(shallow, |el| {
            el.child(modal_field(
                t("clone.shallow_depth"),
                &app.modal_input_3,
                muted,
            ))
        })
        .child(
            div()
                .id("clone-opt-partial")
                .debug_selector(|| "clone-opt-partial".to_string())
                .cursor_pointer()
                .text_xs()
                .text_color(fg)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let ActiveModal::CloneRepo(st) = &mut this.modal {
                        st.partial_clone = !partial;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} {}",
                    if partial { "☑" } else { "☐" },
                    t("clone.partial_clone")
                )),
        )
        .into_any_element()
}
