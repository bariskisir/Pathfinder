use crate::state::{ActiveModal, CloneWizardState, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::component::scroll::ScrollableElement;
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
    let editor_bg = color_to_hsla(p.editor_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let hover = color_to_hsla(p.list_hover_bg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let ctrl_radius = px(f32::from(p.control_radius_px));

    let fetch_all = state.fetch_all_heads_and_tags;
    let inc_sub = state.include_submodules;
    let shallow = state.shallow_clone;
    let partial = state.partial_clone;
    let picker_open = state.branch_picker_open;
    let probing = state.probing_branches;
    let current_branch = state.branch.clone();
    let discovered = state.discovered_branches.clone();
    let probe_err = state
        .probe_status
        .as_ref()
        .and_then(|(ok, msg)| (!ok).then(|| msg.clone()));

    let trigger_label = if !current_branch.is_empty() {
        current_branch.clone()
    } else if probing {
        t("clone.branch_loading")
    } else {
        t("clone.branch_default")
    };

    let mut dropdown_list = div()
        .id("clone-branch-dropdown-list")
        .debug_selector(|| "clone-branch-dropdown-list".to_string())
        .w_full()
        .max_h(px(170.0))
        .overflow_y_scrollbar()
        .rounded(ctrl_radius)
        .bg(editor_bg)
        .border_1()
        .border_color(border)
        .p(px(3.0))
        .flex()
        .flex_col()
        .gap(px(1.0))
        .child({
            let is_default = current_branch.is_empty();
            div()
                .id("clone-branch-opt-default")
                .debug_selector(|| "clone-branch-opt-default".to_string())
                .px(px(6.0))
                .py(px(4.0))
                .rounded(ctrl_radius)
                .cursor_pointer()
                .text_xs()
                .bg(if is_default {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if is_default { sel_fg } else { fg })
                .hover(move |s| {
                    if is_default {
                        s.bg(sel_bg)
                    } else {
                        s.bg(hover)
                    }
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    if let ActiveModal::CloneRepo(st) = &mut this.modal {
                        st.branch.clear();
                        st.branch_picker_open = false;
                    }
                    cx.notify();
                }))
                .child(t("clone.branch_default"))
        });

    for (i, br) in discovered.iter().enumerate() {
        let br_val = br.clone();
        let is_selected = current_branch == *br;
        dropdown_list = dropdown_list.child(
            div()
                .id(SharedString::from(format!("clone-branch-opt-{i}")))
                .debug_selector(move || format!("clone-branch-opt-{i}"))
                .px(px(6.0))
                .py(px(4.0))
                .rounded(ctrl_radius)
                .cursor_pointer()
                .text_xs()
                .bg(if is_selected {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if is_selected { sel_fg } else { fg })
                .hover(move |s| {
                    if is_selected {
                        s.bg(sel_bg)
                    } else {
                        s.bg(hover)
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let ActiveModal::CloneRepo(st) = &mut this.modal {
                        st.branch = br_val.clone();
                        st.branch_picker_open = false;
                    }
                    cx.notify();
                }))
                .child(br.clone()),
        );
    }

    if discovered.is_empty() {
        let empty_msg = if probing {
            t("clone.branch_loading")
        } else if let Some(err) = probe_err {
            err
        } else {
            t("clone.branch_none")
        };
        dropdown_list = dropdown_list.child(
            div()
                .px(px(6.0))
                .py(px(4.0))
                .text_xs()
                .text_color(muted)
                .whitespace_normal()
                .child(empty_msg),
        );
    }

    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(9.0))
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
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t("clone.checkout_branch")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id("clone-branch-picker-btn")
                                .debug_selector(|| "clone-branch-picker-btn".to_string())
                                .flex_1()
                                .min_w(px(0.0))
                                .h(px(28.0))
                                .px(px(8.0))
                                .rounded(ctrl_radius)
                                .bg(editor_bg)
                                .border_1()
                                .border_color(if picker_open { accent } else { border })
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(6.0))
                                .cursor_pointer()
                                .text_xs()
                                .text_color(if current_branch.is_empty() { muted } else { fg })
                                .hover(move |s| s.bg(hover))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let should_probe =
                                        if let ActiveModal::CloneRepo(st) = &mut this.modal {
                                            st.branch_picker_open = !st.branch_picker_open;
                                            st.branch_picker_open
                                                && !st.probing_branches
                                                && st.discovered_branches.is_empty()
                                                && st.probed_url != st.url
                                        } else {
                                            false
                                        };
                                    if should_probe {
                                        this.probe_clone_remote_branches_async(cx);
                                    } else {
                                        cx.notify();
                                    }
                                }))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(trigger_label),
                                )
                                .child(div().text_color(muted).child(if picker_open {
                                    "▴"
                                } else {
                                    "▾"
                                })),
                        )
                        .child(
                            div()
                                .id("clone-branch-refresh-btn")
                                .debug_selector(|| "clone-branch-refresh-btn".to_string())
                                .h(px(28.0))
                                .px(px(8.0))
                                .rounded(ctrl_radius)
                                .bg(widget_bg)
                                .border_1()
                                .border_color(border)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_xs()
                                .text_color(fg)
                                .hover(move |s| s.bg(hover))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.probe_clone_remote_branches_async(cx);
                                }))
                                .child("↻"),
                        ),
                )
                .when(picker_open, |el| el.child(dropdown_list)),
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
