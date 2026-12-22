use crate::state::{ActiveModal, CloneStep, CloneWizardState, PathFinderApp, ToastKind};
use gpui_kit::{App, Context, WeakEntity, Window};
use pathfinder_git::{
    GitRepository, SshLookupTarget, derive_repo_dir_name, extract_clone_url_from_text,
};

impl PathFinderApp {
    /// Opens the 3-step Clone Wizard (`Repository -> Selection -> Local Directory`)
    /// with a sensible default parent folder and optional clipboard URL prefill.
    pub fn open_clone_wizard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let default_parent = self
            .active_tab()
            .and_then(|t| t.repo.root().parent().map(std::path::Path::to_path_buf))
            .or_else(|| {
                self.settings
                    .recent_repos
                    .first()
                    .and_then(|r| r.path.parent().map(std::path::Path::to_path_buf))
            })
            .or_else(|| std::env::current_dir().ok())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();

        let clipboard_url = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .and_then(|txt| extract_clone_url_from_text(&txt));
        let mut state = CloneWizardState {
            parent_dir: default_parent,
            ..Default::default()
        };
        let prefill = clipboard_url.unwrap_or_default();
        if !prefill.is_empty() {
            state.url = prefill.clone();
            state.dir_name = derive_repo_dir_name(&prefill);
        }
        self.open_modal_with_defaults(
            ActiveModal::CloneRepo(state),
            ("Repository URL", &prefill),
            ("", ""),
            ("", ""),
            window,
            cx,
        );
    }

    /// Captures live modal inputs back into `CloneWizardState` for the current wizard step.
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
                        st.probing_branches = false;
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

    /// Transitions between Clone Wizard steps while preserving and syncing all inputs.
    pub fn set_clone_wizard_step(
        &mut self,
        target: CloneStep,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
                self.modal_input_1
                    .update(cx, |s, cx| s.set_value(u, window, cx));
            }
            CloneStep::Selection => {
                should_probe = st.probed_url != st.url && !st.probing_branches;
                let dep = st.shallow_depth.clone();
                self.modal_input_3
                    .update(cx, |s, cx| s.set_value(dep, window, cx));
            }
            CloneStep::LocalDirectory => {
                let parent = st.parent_dir.clone();
                let name = st.dir_name.clone();
                self.modal_input_2
                    .update(cx, |s, cx| s.set_value(parent, window, cx));
                self.modal_input_3
                    .update(cx, |s, cx| s.set_value(name, window, cx));
            }
        }
        self.modal = ActiveModal::CloneRepo(st);
        if should_probe {
            self.probe_clone_remote_branches_async(cx);
        } else {
            cx.notify();
        }
    }

    /// Probes the entered Clone URL off-thread (`git ls-remote --heads`) to verify connectivity
    /// and populate the Step 2 branch dropdown.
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
        if let ActiveModal::CloneRepo(st) = &mut self.modal {
            st.probing_branches = true;
            st.probed_url = url.clone();
        }
        cx.notify();

        let runner = self.runner.clone();
        self.begin_job(self.t("busy.testing_remote").to_string(), cx);
        let url_for_bg = url.clone();
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        GitRepository::list_remote_branches_for_url(&url_for_bg, &runner)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(branches) => {
                            let cnt = branches.len().to_string();
                            let msg = app.tf("remotes.test_ok", &[("count", &cnt)]);
                            if let ActiveModal::CloneRepo(st) = &mut app.modal
                                && st.url.trim() == url
                            {
                                st.probing_branches = false;
                                st.discovered_branches = branches;
                                st.probe_status = Some((true, msg));
                            }
                        }
                        Err(e) => {
                            if let ActiveModal::CloneRepo(st) = &mut app.modal
                                && st.url.trim() == url
                            {
                                st.probing_branches = false;
                            }
                            let return_modal = matches!(app.modal, ActiveModal::CloneRepo(_))
                                .then(|| app.modal.clone());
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
            },
        )
        .detach();
    }
}
