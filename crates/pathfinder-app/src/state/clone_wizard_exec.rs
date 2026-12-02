use crate::state::{ActiveModal, CloneStep, PathFinderApp, ToastKind};
use gpui_kit::component::input::InputState;
use gpui_kit::{AppContext, Context, Entity, WeakEntity, Window};
use pathfinder_git::{
    CloneDestStatus, CloneOptions, derive_repo_dir_name, validate_clone_destination,
};
use std::path::PathBuf;

impl PathFinderApp {
    /// Validates all Clone Wizard fields and launches the asynchronous clone job.
    pub fn finish_clone_wizard(&mut self, cx: &mut Context<Self>) {
        self.sync_clone_inputs_to_state(cx);
        let Some(st) = (match &self.modal {
            ActiveModal::CloneRepo(s) => Some(s.clone()),
            _ => None,
        }) else {
            return;
        };

        let url = st.url.trim().to_string();
        if url.is_empty() {
            let msg = self.t("clone.err_url_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let dest = st.resolved_destination();
        match validate_clone_destination(&dest) {
            CloneDestStatus::Ready => {}
            CloneDestStatus::ExistingGitRepo => {
                let msg = self.t("clone.err_existing_git_repo").to_string();
                self.notify_toast(ToastKind::Warning, msg, cx);
                return;
            }
            CloneDestStatus::NonEmptyDir => {
                let msg = self.t("clone.err_non_empty_dir").to_string();
                self.notify_toast(ToastKind::Warning, msg, cx);
                return;
            }
            CloneDestStatus::InvalidPath => {
                let msg = self.t("clone.err_select_dest").to_string();
                self.notify_toast(ToastKind::Warning, msg, cx);
                return;
            }
        }

        let depth = if st.shallow_clone {
            st.shallow_depth
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|&n| n > 0)
        } else {
            None
        };
        let partial_blob_limit = if st.partial_clone {
            let lim = st.partial_blob_limit.trim();
            Some(if lim.is_empty() {
                "10m".to_string()
            } else {
                lim.to_string()
            })
        } else {
            None
        };
        let opts = CloneOptions {
            branch: (!st.branch.trim().is_empty()).then(|| st.branch.trim().to_string()),
            depth,
            recursive_submodules: st.include_submodules,
            fetch_all_heads_and_tags: st.fetch_all_heads_and_tags,
            partial_blob_limit,
        };
        let group = (!st.target_group.trim().is_empty()).then_some(st.target_group);
        self.clone_repository_into_group_async(url, dest, opts, group, cx);
    }

    /// Launches a non-blocking native OS folder picker and writes the chosen path into `input`.
    pub fn pick_folder_into_input(
        &mut self,
        input: Entity<InputState>,
        title_key: &str,
        update_clone_parent: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let picker_title = self.t(title_key).to_string();
        let current = input.read(cx).value().trim().to_string();
        let start_dir = (!current.is_empty())
            .then(|| PathBuf::from(&current))
            .filter(|p| p.is_dir());
        let wh = window.window_handle();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let picked = cx
                    .background_executor()
                    .spawn(async move {
                        let mut dlg = rfd::FileDialog::new().set_title(&picker_title);
                        if let Some(dir) = start_dir {
                            dlg = dlg.set_directory(dir);
                        }
                        dlg.pick_folder()
                    })
                    .await;
                if let Some(dir) = picked {
                    let text = dir.to_string_lossy().into_owned();
                    let _ = cx.update_window(wh, |_, window, cx| {
                        let _ = this.update(cx, |app, cx| {
                            input.update(cx, |s, cx| s.set_value(text.clone(), window, cx));
                            if let ActiveModal::CloneRepo(st) = &mut app.modal {
                                if update_clone_parent {
                                    st.parent_dir = text;
                                } else if st.step == CloneStep::Repository {
                                    st.url = text.clone();
                                    if st.dir_name_auto || st.dir_name.is_empty() {
                                        st.dir_name = derive_repo_dir_name(&text);
                                    }
                                }
                            }
                            cx.notify();
                        });
                    });
                }
            },
        )
        .detach();
    }

    /// Launches a non-blocking native OS save-file picker and writes the chosen path into `input`.
    pub fn pick_save_file_into_input(
        &mut self,
        input: Entity<InputState>,
        title_key: &str,
        default_name: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let picker_title = self.t(title_key).to_string();
        let start_dir = self.active_tab().map(|t| t.repo.root().to_path_buf());
        let wh = window.window_handle();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let picked = cx
                    .background_executor()
                    .spawn(async move {
                        let mut dlg = rfd::FileDialog::new().set_title(&picker_title);
                        if let Some(dir) = start_dir {
                            dlg = dlg.set_directory(dir);
                        }
                        if let Some(name) = default_name {
                            dlg = dlg.set_file_name(&name);
                        }
                        dlg.save_file()
                    })
                    .await;
                if let Some(file) = picked {
                    let text = file.to_string_lossy().into_owned();
                    let _ = cx.update_window(wh, |_, window, cx| {
                        let _ = this.update(cx, |_app, cx| {
                            input.update(cx, |s, cx| s.set_value(text, window, cx));
                            cx.notify();
                        });
                    });
                }
            },
        )
        .detach();
    }
}
