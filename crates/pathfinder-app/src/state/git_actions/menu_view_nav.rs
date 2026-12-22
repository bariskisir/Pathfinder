use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp};
use crate::ui::views::split_diff::{PendingSplitScroll, SplitScrollTarget};
use gpui_kit::{AppContext, AsyncApp, Context, ScrollStrategy, WeakEntity, Window};
use pathfinder_core::{DiffViewMode, Perspective};

impl PathFinderApp {
    /// Steps to the previous (`-1`) or next (`+1`) change in File Compare or Changes pane.
    pub fn navigate_diff_change(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.open_menu = None;
        if matches!(self.modal, ActiveModal::CommitInspector { .. }) {
            self.navigate_commit_diff_change(delta, cx);
            return;
        }
        if self
            .active_tab()
            .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::FileCompare { .. }))
        {
            self.navigate_file_compare_change(delta, cx);
            return;
        }
        if self
            .active_tab()
            .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::IndexEditor { .. }))
        {
            self.navigate_index_editor_change(delta, cx);
            return;
        }
        let mode = self.settings.diff_mode;
        let Some((hunk_rows, handle, pending_split)) = self.active_tab().and_then(|tab| {
            let fd = tab.current_diffs.first()?;
            if fd.hunks.is_empty() {
                return None;
            }
            Some((
                compute_diff_hunk_row_indices(fd),
                tab.diff_scroll_handle.clone(),
                tab.pending_diff_scroll.clone(),
            ))
        }) else {
            return;
        };
        let total = hunk_rows.len();
        let next = if delta >= 0 {
            (self.diff_hunk_cursor + 1) % total
        } else if self.diff_hunk_cursor == 0 {
            total - 1
        } else {
            self.diff_hunk_cursor - 1
        };
        self.diff_hunk_cursor = next;
        if mode == DiffViewMode::Split {
            pending_split.set(Some(PendingSplitScroll {
                target: SplitScrollTarget::Hunk(next),
                strategy: ScrollStrategy::Top,
            }));
        } else {
            handle.scroll_to_item(hunk_rows[next], ScrollStrategy::Top);
        }
        cx.notify();
    }

    pub fn toggle_show_toolbar(&mut self, cx: &mut Context<Self>) {
        self.settings.show_toolbar = !self.settings.show_toolbar;
        self.persist_settings();
        cx.notify();
    }

    pub fn open_command_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_modal_with_defaults(
            ActiveModal::CommandPalette,
            ("Filter", ""),
            ("", ""),
            ("", ""),
            window,
            cx,
        );
        self.modal_input_1.update(cx, |s, cx| s.focus(window, cx));
    }

    pub fn open_find_object(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            self.open_modal_with_defaults(
                ActiveModal::FindObject {
                    tracked_files: Vec::new(),
                },
                ("Filter", ""),
                ("", ""),
                ("", ""),
                window,
                cx,
            );
            self.modal_input_1.update(cx, |s, cx| s.focus(window, cx));
            return;
        };
        let wh = window.window_handle();
        let busy = self.t("busy.loading_objects").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let tracked = cx
                    .background_executor()
                    .spawn(async move { repo.list_tracked_files().unwrap_or_default() })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.open_modal_with_defaults(
                            ActiveModal::FindObject {
                                tracked_files: tracked,
                            },
                            ("Filter", ""),
                            ("", ""),
                            ("", ""),
                            window,
                            cx,
                        );
                        app.modal_input_1.update(cx, |s, cx| s.focus(window, cx));
                    });
                });
            },
        )
        .detach();
    }

    pub fn open_object_target(&mut self, kind: &str, value: String, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        match kind {
            "repo" => {
                self.open_repo_bookmark(std::path::Path::new(&value), cx);
            }
            "file" => {
                if !matches!(
                    self.perspective,
                    Perspective::WorkingTree | Perspective::Review
                ) {
                    self.set_perspective(Perspective::WorkingTree, cx);
                }
                self.select_file(value.clone(), false, cx);
                self.open_file_compare(Some(value), cx);
            }
            "branch" => {
                if let Some(tab) = self.active_tab_mut() {
                    tab.selected_branch = Some(value.clone());
                }
                self.checkout_ref(&value, cx);
            }
            "tag" => {
                if let Some(tab) = self.active_tab_mut() {
                    tab.selected_tag = Some(value.clone());
                }
                self.set_perspective(Perspective::LogGraph, cx);
                self.select_commit_async(value, cx);
            }
            _ => {
                self.set_perspective(Perspective::LogGraph, cx);
                self.select_commit_async(value, cx);
            }
        }
    }
}

fn compute_diff_hunk_row_indices(fd: &pathfinder_git::FileDiff) -> Vec<usize> {
    let mut out = Vec::with_capacity(fd.hunks.len());
    let mut row = 0usize;
    for hunk in &fd.hunks {
        out.push(row);
        row += 1 + hunk.lines.len();
    }
    out
}
