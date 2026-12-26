use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};

impl PathFinderApp {
    pub fn open_reflog(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.detail_windows.focus_special_view = true;
        self.reflog_scroll.set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let root = repo.root().to_path_buf();
        let busy = self.t("busy.loading_reflog").to_string();
        self.begin_job(busy, cx);

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx.background_executor().spawn(async move { repo.reflog(120) }).await;

            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                match res {
                    Ok(entries) => {
                        if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                            tab.special_view = ActiveSpecialView::Reflog { entries, selected_idx: Some(0) };
                        }
                        cx.notify();
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }

    pub fn run_compare_refs(&mut self, base_ref: String, target_ref: String, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.compare_request = tab.compare_request.wrapping_add(1);
        let request = (tab.session_id, tab.compare_request);
        let repo = tab.repo.clone();
        let opts = self.diff_options();
        let b = base_ref.clone();
        let t = target_ref.clone();
        self.modal = ActiveModal::None;
        self.detail_windows.focus_special_view = true;
        self.special_view_focus = crate::state::SplitFocusArea::List;
        self.cmp_files_scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        self.cmp_files_scroll.base_handle().set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        let busy = self.tf("busy.comparing_refs", &[("base", &base_ref), ("target", &target_ref)]);
        self.begin_job(busy, cx);

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx.background_executor().spawn(async move { repo.compare_refs(&b, &t, &opts) }).await;

            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                let Some(tab) = app.tabs.iter_mut().find(|tab| (tab.session_id, tab.compare_request) == request)
                else {
                    return;
                };
                match res {
                    Ok(diffs) => {
                        tab.special_view =
                            ActiveSpecialView::CompareDiff { base_ref, target_ref, diffs, selected_file_idx: 0 };
                        cx.notify();
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                }
            });
        })
        .detach();
    }
}
