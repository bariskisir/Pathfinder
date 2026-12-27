use crate::foundation::CommitCommentMode;
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{Context, Window};

impl PathFinderApp {
    pub fn commit_from_panel(&mut self, and_push: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.submit_commit(false, and_push, None, window, cx)
    }

    pub(super) fn prepare_message(
        &mut self,
        raw: &str,
        dialog: bool,
        and_push: bool,
        strip: Option<bool>,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let tab = self.active_tab()?;
        let marker = &tab.comment_marker;
        let mode = self.settings.commit_comment_mode;
        if strip.is_none() && mode == CommitCommentMode::Ask && raw.lines().any(|l| l.starts_with(marker)) {
            self.modal = ActiveModal::CommitComments { dialog, and_push };
            cx.notify();
            return None;
        }
        let remove = strip.unwrap_or(mode == CommitCommentMode::Strip);
        let mut lines: Vec<_> = raw.lines().filter(|l| !remove || !l.starts_with(marker)).collect();
        if self.settings.commit_strip_whitespace {
            for line in &mut lines {
                *line = line.trim_end();
            }
            while lines.last() == Some(&"") {
                lines.pop();
            }
        }
        Some(lines.join("\n"))
    }
}
