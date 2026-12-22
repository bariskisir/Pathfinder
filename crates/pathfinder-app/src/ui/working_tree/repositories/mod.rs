mod dir_rows;
mod group_row;
mod repo_row;

use crate::state::{FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use dir_rows::push_active_dir_rows;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use group_row::{render_group_header, render_header_actions};
use repo_row::render_repo_row;
use std::collections::HashSet;
use std::path::PathBuf;

/// Unified Left Pane: Repositories (grouped & starred) with the active
/// repository's collapsible Directory tree merged directly underneath it.
///
/// - Single-click on a repository selects it (or resets directory filter if active).
/// - Double-click on a repository opens / switches to it.
/// - Right-click opens full Repository, Group, or Directory context menus.
pub fn render_repositories_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let title = app.t("pane.repositories").to_string();
    let bg = color_to_hsla(p.sidebar_bg);
    let muted = color_to_hsla(p.muted_fg);

    let active_root = app.active_tab().map(|t| t.repo.root().to_path_buf());
    let selected_repo = app.selected_repo_path.clone();
    let open_roots: HashSet<PathBuf> = app
        .tabs
        .iter()
        .map(|t| t.repo.root().to_path_buf())
        .collect();
    let active_branch_map: Vec<(PathBuf, String, usize, usize, usize, Option<String>)> = app
        .tabs
        .iter()
        .map(|t| {
            let (s, u, un, c) = t.status_counts;
            let remote_url = t
                .remotes
                .iter()
                .find(|r| r.name == "origin")
                .or_else(|| t.remotes.first())
                .map(|r| r.fetch_url.clone());
            (
                t.repo.root().to_path_buf(),
                t.status.branch.display_name(),
                s + u + un + c,
                t.status.branch.ahead,
                t.status.branch.behind,
                remote_url,
            )
        })
        .collect();

    let active_dirs_expanded = app.active_repo_dirs_expanded;
    let active_selected_dir = app.active_tab().and_then(|t| t.selected_dir.clone());
    let active_dir_tree = if active_dirs_expanded {
        app.active_tab()
            .map(|t| (t.dir_tree.clone(), t.expanded_dirs.clone()))
    } else {
        None
    };
    let empty_repos_lbl = app.t("repos.empty").to_string();

    let repos = app.settings.ordered_repos();
    let groups = app.settings.repo_groups.clone();
    let header_actions = render_header_actions(&p, cx).into_any_element();

    let repos_scroll = app.repos_scroll.clone();
    let mut list = div()
        .id("repos-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&repos_scroll)
        .p(px(4.0))
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(1.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::Repositories, w, cx)),
        );

    let mut rows: Vec<gpui_kit::AnyElement> = Vec::new();
    let mut dir_row_id = 0usize;

    let closed_remote_urls = &app.repo_remote_urls;
    let show_repo_path = app.settings.show_repository_path;

    let push_repo_and_dirs = |rows: &mut Vec<gpui_kit::AnyElement>,
                              idx: usize,
                              indent_px: f32,
                              repo: pathfinder_core::RepoBookmark,
                              dir_row_id: &mut usize,
                              cx: &mut Context<PathFinderApp>| {
        let is_active = active_root.as_deref() == Some(repo.path.as_path());
        let is_open = open_roots.contains(&repo.path);
        let is_selected = if is_active {
            active_selected_dir.is_none()
        } else {
            selected_repo.as_deref() == Some(repo.path.as_path())
        };
        let meta_entry = active_branch_map
            .iter()
            .find(|(r, _, _, _, _, _)| r == &repo.path);
        let remote_url = meta_entry
            .and_then(|(_, _, _, _, _, url)| url.clone())
            .or_else(|| closed_remote_urls.get(&repo.path).and_then(Clone::clone));
        let meta = meta_entry.map(|(_, br, dirty, ahead, behind, _)| repo_row::RepoRowMeta {
            branch: br.clone(),
            dirty: *dirty,
            ahead: *ahead,
            behind: *behind,
        });

        rows.push(
            render_repo_row(
                idx,
                indent_px,
                repo,
                is_active,
                is_open,
                is_selected,
                active_dirs_expanded,
                show_repo_path,
                remote_url,
                meta,
                &p,
                cx,
            )
            .into_any_element(),
        );

        if is_active
            && active_dirs_expanded
            && let Some((tree, expanded_dirs)) = &active_dir_tree
        {
            push_active_dir_rows(
                rows,
                indent_px,
                tree,
                expanded_dirs,
                active_selected_dir.as_deref(),
                dir_row_id,
                &p,
                cx,
            );
        }
    };

    if repos.is_empty() {
        rows.push(
            div()
                .p(px(8.0))
                .text_xs()
                .text_color(muted)
                .child(empty_repos_lbl)
                .into_any_element(),
        );
    } else if groups.len() <= 1 {
        for (idx, repo) in repos.into_iter().enumerate() {
            push_repo_and_dirs(&mut rows, idx, 0.0, repo, &mut dir_row_id, cx);
        }
    } else {
        let mut row_counter = 0usize;
        for (g_idx, grp) in groups.into_iter().enumerate() {
            let members: Vec<_> = repos
                .iter()
                .filter(|r| r.group.as_deref().unwrap_or("Repositories") == grp.name.as_str())
                .cloned()
                .collect();

            rows.push(
                render_group_header(g_idx, &grp.name, grp.expanded, members.len(), &p, cx)
                    .into_any_element(),
            );

            if grp.expanded {
                for repo in members {
                    push_repo_and_dirs(&mut rows, row_counter, 8.0, repo, &mut dir_row_id, cx);
                    row_counter += 1;
                }
            }
        }
    }

    list = list.children(rows);

    let focused = app.focused_pane == FocusedPane::Repositories;
    let header = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "pane-tab-repos",
            label: title,
            active: true,
            on_select: Some(Box::new(|a, cx| {
                a.focused_pane = FocusedPane::Repositories;
                cx.notify();
            })),
            on_close: Some(Box::new(|a, cx| {
                a.settings.pane_visibility.repositories = false;
                a.persist_settings();
                cx.notify();
            })),
        }],
        focused,
        Some(header_actions),
        &p,
        cx,
    );

    div()
        .debug_selector(|| "pane-repositories".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .child(header)
        .child(
            div()
                .id("repos-scroll-wrap")
                .relative()
                .flex_1()
                .w_full()
                .overflow_hidden()
                .child(list)
                .vertical_scrollbar(&repos_scroll),
        )
}
