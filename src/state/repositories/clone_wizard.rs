use crate::git::{GitRepository, SshLookupTarget, derive_repo_dir_name, extract_clone_url_from_text};
use crate::state::{ActiveModal, CloneStep, CloneWizardState, PathFinderApp, ToastKind};
use gpui_kit::{App, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn open_clone_wizard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let default_parent = self
            .active_tab()
            .and_then(|t| t.repo.root().parent().map(std::path::Path::to_path_buf))
            .or_else(|| {
                self.settings.recent_repos.first().and_then(|r| r.path.parent().map(std::path::Path::to_path_buf))
            })
            .or_else(|| std::env::current_dir().ok())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();

        let clipboard_url = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .and_then(|txt| extract_clone_url_from_text(&txt));
        let mut state = CloneWizardState { parent_dir: default_parent, ..Default::default() };
        let prefill = clipboard_url.unwrap_or_default();
        if !prefill.is_empty() {
            state.url = prefill.clone();
            state.dir_name = derive_repo_dir_name(&prefill);
        }
        self.open_modal(ActiveModal::CloneRepo(state), &[&prefill], window, cx);
    }

    pub fn sync_clone_inputs_to_state(&mut self, cx: &App) {
        let m1 = self.modal_input_1.read(cx).value().trim().to_string();
        let m2 = self.modal_input_2.read(cx).value().trim().to_string();
        let m3 = self.modal_input_3.read(cx).value().trim().to_string();
        if let ActiveModal::CloneRepo(st) = &mut self.modal {
            match st.step {
                CloneStep::Repository => {
                    if st.url != m1 {
                        st.url = m1;
                        st.discovered_branches.clear();
                        st.probed_url.clear();
                        st.probe_status = None;
                        st.probe_request = None;
                        st.default_branch = None;
                        st.branch_picker_open = false;
                        st.branch.clear();
                    }
                    if st.dir_name_auto || st.dir_name.is_empty() {
                        st.dir_name = derive_repo_dir_name(&st.url);
                    }
                }
                CloneStep::Selection => {
                    if !m3.is_empty() {
                        st.shallow_depth = m3;
                    }
                }
                CloneStep::LocalDirectory => {
                    st.parent_dir = m2;
                    st.dir_name = m3;
                }
            }
        }
    }

    pub fn set_clone_wizard_step(&mut self, target: CloneStep, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_clone_inputs_to_state(cx);
        let Some(mut st) = (match &self.modal {
            ActiveModal::CloneRepo(s) => Some(s.clone()),
            _ => None,
        }) else {
            return;
        };

        if target != CloneStep::Repository && st.url.trim().is_empty() {
            let msg = self.t("clone.err_url_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        if st.dir_name_auto || st.dir_name.is_empty() {
            st.dir_name = derive_repo_dir_name(&st.url);
        }
        st.step = target;
        st.branch_picker_open = false;

        let mut should_probe = false;
        match target {
            CloneStep::Repository => {
                let u = st.url.clone();
                self.modal_input_1.update(cx, |s, cx| s.set_value(u, window, cx));
            }
            CloneStep::Selection => {
                should_probe = st.probed_url != st.url && st.probe_request.is_none();
                let dep = st.shallow_depth.clone();
                self.modal_input_3.update(cx, |s, cx| s.set_value(dep, window, cx));
            }
            CloneStep::LocalDirectory => {
                let parent = st.parent_dir.clone();
                let name = st.dir_name.clone();
                self.modal_input_2.update(cx, |s, cx| s.set_value(parent, window, cx));
                self.modal_input_3.update(cx, |s, cx| s.set_value(name, window, cx));
            }
        }
        self.modal = ActiveModal::CloneRepo(st);
        if should_probe {
            self.probe_clone_remote_branches_async(cx);
        } else {
            cx.notify();
        }
    }

    pub fn probe_clone_remote_branches_async(&mut self, cx: &mut Context<Self>) {
        self.sync_clone_inputs_to_state(cx);
        let url = match &self.modal {
            ActiveModal::CloneRepo(st) => st.url.trim().to_string(),
            _ => return,
        };
        if url.is_empty() {
            let msg = self.t("clone.err_url_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let request = uuid::Uuid::new_v4();
        if let ActiveModal::CloneRepo(st) = &mut self.modal {
            st.probe_request = Some(request);
            st.probe_status = None;
            st.probed_url = url.clone();
        }
        cx.notify();

        let runner = self.runner.clone();
        self.begin_job(self.t("busy.testing_remote").to_string(), cx);
        let url_for_bg = url.clone();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move { GitRepository::list_remote_branches_for_url(&url_for_bg, &runner) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                let ActiveModal::CloneRepo(st) = &mut app.modal else { return };
                if st.probe_request != Some(request) || st.url != url {
                    return;
                }
                st.probe_request = None;
                match res {
                    Ok((default, branches)) => {
                        let cnt = branches.len().to_string();
                        st.default_branch = default;
                        st.discovered_branches = branches;
                        let msg = app.tf("remotes.test_ok", &[("count", &cnt)]);
                        if let ActiveModal::CloneRepo(st) = &mut app.modal {
                            st.probe_status = Some((true, msg));
                        }
                    }
                    Err(e) => {
                        st.probed_url.clear();
                        let return_modal = Some(app.modal.clone());
                        let handled = app.try_handle_ssh_host_key_error(
                            &e,
                            SshLookupTarget::Url(url.clone()),
                            return_modal,
                            Box::new(PathFinderApp::probe_clone_remote_branches_async),
                            cx,
                        );
                        if !handled
                            && let ActiveModal::CloneRepo(st) = &mut app.modal
                            && st.url.trim() == url
                        {
                            st.probe_status = Some((false, e.to_string()));
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
