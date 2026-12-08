use crate::state::{ActiveModal, CloneStep, CloneWizardState, PathFinderApp, ToastKind};
use gpui_kit::{App, Context, WeakEntity, Window};
use pathfinder_git::{GitRepository, SshLookupTarget, derive_repo_dir_name};

impl PathFinderApp {
    /// Opens the 3-step Clone Wizard (`Repository -> Selection -> Local Directory`)
    /// with a sensible default parent folder so the user can pick/edit destination cleanly.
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

        let state = CloneWizardState {
            parent_dir: default_parent,
            ..Default::default()
        };
        self.open_modal_with_defaults(
            ActiveModal::CloneRepo(state),
            ("Repository URL", ""),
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
                    st.url = m1;
                    if st.dir_name_auto || st.dir_name.is_empty() {
                        st.dir_name = derive_repo_dir_name(&st.url);
                    }
                }
                CloneStep::Selection => {
                    st.branch = m2;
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

        match target {
            CloneStep::Repository => {
                let u = st.url.clone();
                self.modal_input_1
                    .update(cx, |s, cx| s.set_value(u, window, cx));
            }
            CloneStep::Selection => {
                let br = st.branch.clone();
                let dep = st.shallow_depth.clone();
                self.modal_input_2
                    .update(cx, |s, cx| s.set_value(br, window, cx));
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
        cx.notify();
    }

    /// Probes the entered Clone URL off-thread (`git ls-remote --heads`) to verify connectivity
    /// and populate quick-pick branch pills in Step 2.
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
                            if let ActiveModal::CloneRepo(st) = &mut app.modal {
                                st.discovered_branches = branches;
                                st.probe_status = Some((true, msg));
                            }
                        }
                        Err(e) => {
                            let return_modal = matches!(app.modal, ActiveModal::CloneRepo(_))
                                .then(|| app.modal.clone());
                            let handled = app.try_handle_ssh_host_key_error(
                                &e,
                                SshLookupTarget::Url(url),
                                return_modal,
                                Box::new(PathFinderApp::probe_clone_remote_branches_async),
                                cx,
                            );
                            if !handled && let ActiveModal::CloneRepo(st) = &mut app.modal {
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
