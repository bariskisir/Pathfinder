use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp, types::WorktreeAction};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, modal_path_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

pub(in crate::ui::dialogs::advanced) fn render(
    app: &PathFinderApp,
    action: WorktreeAction,
    loading: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let t = |key: &str| app.t(key).to_owned();
    let title = t(match action {
        WorktreeAction::Manage => "dialog.worktrees_title",
        WorktreeAction::Add => "menu.repo.add_worktree",
        WorktreeAction::Remove(_) => "menu.repo.remove_worktree",
        WorktreeAction::Prune => "menu.repo.prune_worktrees",
    });
    let mut body = div().flex().flex_col().gap(px(10.)).text_sm();
    let mut buttons = div().flex().flex_wrap().justify_end().gap(px(8.));
    let mut list = div()
        .id("worktree-choice")
        .max_h(px(210.))
        .overflow_y_scrollbar()
        .bg(color_to_hsla(p.editor_bg))
        .border_1()
        .border_color(color_to_hsla(p.border));
    let row = |idx: usize, label: String, selected: bool| {
        let hover = color_to_hsla(p.list_hover_bg);
        div()
            .id(("worktree-option", idx))
            .debug_selector(move || format!("worktree-option-{idx}"))
            .cursor_pointer()
            .px(px(8.))
            .py(px(5.))
            .text_xs()
            .whitespace_normal()
            .when(selected, |el| {
                el.bg(color_to_hsla(p.list_active_selection_bg))
                    .text_color(color_to_hsla(p.list_active_selection_fg))
            })
            .hover(move |s| if selected { s } else { s.bg(hover) })
            .child(label)
    };
    if loading {
        body = body.child(t("busy.loading_worktrees"));
    } else {
        match action {
            WorktreeAction::Add => {
                let branches = app.available_worktree_branches();
                if branches.is_empty() {
                    body = body.child(t("worktrees.no_branch"));
                } else {
                    let selected = app.modal_input_3.read(cx).value();
                    let ready = branches.iter().any(|b| b == selected.as_str());
                    for (idx, name) in branches.into_iter().enumerate() {
                        list = list.child(row(idx, name.clone(), name == selected.as_str()).on_click(
                            cx.listener(move |a, _, w, cx| {
                                a.modal_input_3.update(cx, |s, cx| s.set_value(name.clone(), w, cx));
                                cx.notify();
                            }),
                        ));
                    }
                    body = body.child(t("worktrees.choose")).child(list).child(modal_path_field(
                        t("field.worktree_dir"),
                        &app.modal_input_1,
                        "worktree-browse-dir",
                        t("common.browse"),
                        p,
                        cx,
                        Box::new(|a, w, cx| {
                            a.pick_folder_into_input(a.modal_input_1.clone(), "field.worktree_dir", false, w, cx)
                        }),
                    ));
                    if ready {
                        buttons = buttons.child(primary_btn(
                            "worktree-create",
                            t("worktrees.add_btn"),
                            p,
                            cx,
                            Box::new(|a, _, cx| a.submit_worktree_dialog(cx)),
                        ));
                    }
                }
                buttons = buttons.child(secondary_btn(
                    "worktree-manager",
                    t("menu.branch.worktrees"),
                    p,
                    cx,
                    Box::new(PathFinderApp::open_worktrees_modal),
                ));
            }
            WorktreeAction::Remove(selected) => {
                let paths = app.removable_worktrees();
                if paths.is_empty() {
                    body = body.child(t("worktrees.no_remove"));
                } else {
                    let ready = selected.as_ref().is_some_and(|p| paths.contains(p));
                    for (idx, path) in paths.into_iter().enumerate() {
                        list = list.child(
                            row(idx, path.display().to_string(), selected.as_ref() == Some(&path)).on_click(
                                cx.listener(move |a, _, _, cx| {
                                    if let ActiveModal::WorktreeDialog {
                                        action: WorktreeAction::Remove(slot),
                                        ..
                                    } = &mut a.modal
                                    {
                                        *slot = Some(path.clone());
                                        cx.notify();
                                    }
                                }),
                            ),
                        );
                    }
                    body = body.child(t("worktrees.remove_warning")).child(list);
                    if ready {
                        buttons = buttons.child(danger_btn(
                            "worktree-remove",
                            t("common.remove"),
                            p,
                            cx,
                            Box::new(|a, _, cx| a.submit_worktree_dialog(cx)),
                        ));
                    }
                }
            }
            WorktreeAction::Prune => {
                let stale: Vec<_> = app
                    .active_tab()
                    .into_iter()
                    .flat_map(|tab| &tab.worktrees)
                    .filter(|wt| wt.is_prunable && !wt.is_locked)
                    .map(|wt| wt.path.display().to_string())
                    .collect();
                if stale.is_empty() {
                    body = body.child(t("worktrees.no_prune"));
                } else {
                    body = body.child(t("worktrees.prune_warning")).child(list.child(stale.join("\n")));
                    buttons = buttons.child(danger_btn(
                        "worktree-prune",
                        t("worktrees.prune_stale"),
                        p,
                        cx,
                        Box::new(|a, _, cx| a.submit_worktree_dialog(cx)),
                    ));
                }
            }
            WorktreeAction::Manage => {}
        }
    }
    buttons = buttons.child(secondary_btn(
        "m-cancel",
        t("common.cancel"),
        p,
        cx,
        Box::new(|a, _, cx| a.close_inspector_modal(cx)),
    ));
    (title, 580., body.child(buttons).into_any_element())
}
