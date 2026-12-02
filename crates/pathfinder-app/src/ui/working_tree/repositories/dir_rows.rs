use crate::state::{ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::DirectoryNode;
use std::collections::HashSet;

#[allow(clippy::too_many_arguments)]
pub(super) fn push_active_dir_rows(
    rows: &mut Vec<gpui_kit::AnyElement>,
    indent_px: f32,
    tree: &DirectoryNode,
    expanded_dirs: &HashSet<String>,
    active_selected_dir: Option<&str>,
    dir_row_id: &mut usize,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let mod_fg = color_to_hsla(p.git_modified);

    let mut flat_dirs: Vec<(usize, String, String, usize, bool)> = Vec::new();
    for child in &tree.children {
        flatten_dir_tree(child, 0, expanded_dirs, &mut flat_dirs);
        if flat_dirs.len() >= 400 {
            flat_dirs.truncate(400);
            break;
        }
    }

    for (depth, rel_path, name, changed, has_children) in flat_dirs {
        let is_dir_sel = active_selected_dir == Some(rel_path.as_str());
        let is_exp = expanded_dirs.contains(&rel_path);
        let rel_click = Some(rel_path.clone());
        let rel_toggle = rel_path.clone();
        let rel_ctx = rel_path.clone();
        let name_ctx = name.clone();
        let row_id = *dir_row_id;
        *dir_row_id += 1;

        rows.push(
            div()
                .id(SharedString::from(format!("dir-row-{row_id}")))
                .w_full()
                .pl(px(indent_px + 18.0 + (depth as f32) * 14.0))
                .pr(px(6.0))
                .py(px(2.5))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .text_xs()
                .bg(if is_dir_sel {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if is_dir_sel { sel_fg } else { fg })
                .hover(move |s| {
                    if is_dir_sel {
                        s.bg(sel_bg)
                    } else {
                        s.bg(hover)
                    }
                })
                .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                    this.focus_pane(FocusedPane::Repositories, w, cx);
                    if evt.click_count() >= 2 && has_children {
                        this.toggle_directory_expanded(rel_path.clone(), cx);
                    }
                    this.select_directory(rel_click.clone(), cx);
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                        cx.stop_propagation();
                        this.focus_pane(FocusedPane::Repositories, w, cx);
                        this.select_directory(Some(rel_ctx.clone()), cx);
                        this.open_context_menu(
                            ContextMenuTarget::Directory {
                                rel_path: rel_ctx.clone(),
                                name: name_ctx.clone(),
                            },
                            evt.position,
                            cx,
                        );
                    }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .overflow_hidden()
                        .child(
                            div()
                                .id(SharedString::from(format!("dir-exp-{row_id}")))
                                .w(px(12.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.toggle_directory_expanded(rel_toggle.clone(), cx);
                                }))
                                .when(has_children, |el| {
                                    el.child(
                                        Icon::new(if is_exp {
                                            IconName::ChevronDown
                                        } else {
                                            IconName::ChevronRight
                                        })
                                        .size(px(10.0))
                                        .text_color(if is_dir_sel { sel_fg } else { muted }),
                                    )
                                }),
                        )
                        .child(
                            Icon::new(if is_exp && has_children {
                                IconName::FolderOpen
                            } else {
                                IconName::Folder
                            })
                            .size(px(12.0))
                            .text_color(if is_dir_sel {
                                sel_fg
                            } else {
                                accent
                            }),
                        )
                        .child(name),
                )
                .when(changed > 0, |el| {
                    el.child(
                        div()
                            .text_color(if is_dir_sel { sel_fg } else { mod_fg })
                            .child(format!("{changed}")),
                    )
                })
                .into_any_element(),
        );
    }
}

fn flatten_dir_tree(
    node: &DirectoryNode,
    depth: usize,
    expanded: &HashSet<String>,
    out: &mut Vec<(usize, String, String, usize, bool)>,
) {
    let has_children = !node.children.is_empty();
    out.push((
        depth,
        node.rel_path.clone(),
        node.name.clone(),
        node.changed_count,
        has_children,
    ));
    if has_children && expanded.contains(&node.rel_path) {
        for child in &node.children {
            flatten_dir_tree(child, depth + 1, expanded, out);
        }
    }
}
