use crate::assets::PathfinderIcon;
use crate::state::{ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::pf_icon;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    AppContext, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

#[derive(Clone)]
pub(super) struct DraggedRepoPayload {
    pub path: PathBuf,
    pub label: String,
}

struct DraggedRepoGhost(String);

impl Render for DraggedRepoGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(3.0))
            .rounded(px(4.0))
            .text_xs()
            .child(self.0.clone())
    }
}

#[derive(Clone)]
pub(super) struct RepoRowMeta {
    pub branch: String,
    pub dirty: usize,
    pub ahead: usize,
    pub behind: usize,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_repo_row(
    idx: usize,
    indent_px: f32,
    repo: pathfinder_core::RepoBookmark,
    is_active: bool,
    is_open: bool,
    is_selected: bool,
    active_dirs_expanded: bool,
    show_path: bool,
    remote_url: Option<String>,
    meta: Option<RepoRowMeta>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let mod_fg = color_to_hsla(p.git_modified);
    let out_fg = color_to_hsla(p.outgoing_fg);
    let in_fg = color_to_hsla(p.incoming_fg);

    let path_click = repo.path.clone();
    let path_star = repo.path.clone();
    let path_ctx = repo.path.clone();
    let path_drag = repo.path.clone();
    let path_drop = repo.path.clone();
    let name_ctx = repo.name.clone();
    let name_drag = repo.name.clone();
    let fav_ctx = repo.favorite;
    let path_display = repo.path.display().to_string();
    let remote_icon = PathfinderIcon::for_remote_url(remote_url.as_deref());

    div()
        .id(SharedString::from(format!("repo-bm-{idx}")))
        .w_full()
        .pl(px(4.0 + indent_px))
        .pr(px(6.0))
        .py(px(3.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(4.0))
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
        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
            this.focus_pane(FocusedPane::Repositories, w, cx);
            if evt.click_count() >= 2 {
                this.open_repo_bookmark(&path_click, cx);
            } else if is_active {
                this.select_directory(None, cx);
            } else {
                this.select_repo_bookmark(path_click.clone(), cx);
            }
        }))
        .on_drag(
            DraggedRepoPayload {
                path: path_drag,
                label: name_drag,
            },
            |payload, _, _, cx| cx.new(|_| DraggedRepoGhost(payload.label.clone())),
        )
        .on_drop::<DraggedRepoPayload>(cx.listener(
            move |this, payload: &DraggedRepoPayload, _, cx| {
                if this.settings.reorder_repo(&payload.path, &path_drop) {
                    this.persist_settings();
                    cx.notify();
                }
            },
        ))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                cx.stop_propagation();
                this.focus_pane(FocusedPane::Repositories, w, cx);
                this.select_repo_bookmark(path_ctx.clone(), cx);
                this.open_context_menu(
                    ContextMenuTarget::Repository {
                        path: path_ctx.clone(),
                        name: name_ctx.clone(),
                        is_open,
                        favorite: fav_ctx,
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
                        .id(SharedString::from(format!("repo-exp-{idx}")))
                        .w(px(12.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(is_active, |el| {
                            el.on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_active_repo_dirs(cx);
                            }))
                            .child(
                                Icon::new(if active_dirs_expanded {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .size(px(10.0))
                                .text_color(if is_selected { sel_fg } else { muted }),
                            )
                        }),
                )
                .child(pf_icon(
                    remote_icon,
                    13.0,
                    if is_selected {
                        sel_fg
                    } else if is_active {
                        accent
                    } else if is_open {
                        color_to_hsla(p.git_modified)
                    } else {
                        muted
                    },
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .font_weight(if is_active {
                                            gpui_kit::FontWeight::SEMIBOLD
                                        } else {
                                            gpui_kit::FontWeight::NORMAL
                                        })
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(repo.name),
                                )
                                .when_some(meta, |el, m| {
                                    el.child(
                                        div()
                                            .text_color(if is_selected { sel_fg } else { muted })
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(format!("({})", m.branch)),
                                    )
                                    .when(m.dirty > 0, |e2| {
                                        e2.child(
                                            div()
                                                .text_color(if is_selected {
                                                    sel_fg
                                                } else {
                                                    mod_fg
                                                })
                                                .child(format!("*{}", m.dirty)),
                                        )
                                    })
                                    .when(m.ahead > 0, |e2| {
                                        e2.child(
                                            div()
                                                .text_size(rems(0.6875))
                                                .text_color(if is_selected {
                                                    sel_fg
                                                } else {
                                                    out_fg
                                                })
                                                .child(format!("↑{}", m.ahead)),
                                        )
                                    })
                                    .when(m.behind > 0, |e2| {
                                        e2.child(
                                            div()
                                                .text_size(rems(0.6875))
                                                .text_color(if is_selected {
                                                    sel_fg
                                                } else {
                                                    in_fg
                                                })
                                                .child(format!("↓{}", m.behind)),
                                        )
                                    })
                                }),
                        )
                        .when(show_path, |el| {
                            el.child(
                                div()
                                    .text_size(rems(0.625))
                                    .text_color(if is_selected { sel_fg } else { muted })
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(path_display),
                            )
                        }),
                ),
        )
        .when(repo.favorite, |el| {
            el.child(
                div()
                    .id(SharedString::from(format!("repo-fav-{idx}")))
                    .px(px(2.0))
                    .text_color(color_to_hsla(p.warning_fg))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.settings.toggle_favorite(&path_star);
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child("★"),
            )
        })
}
