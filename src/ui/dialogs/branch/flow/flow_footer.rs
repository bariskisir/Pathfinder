use super::*;

pub(super) fn footer(
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    cat: &crate::foundation::Catalog,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let t = |k: &str| cat.t(k).to_string();
    div()
        .w_full()
        .pt(px(8.0))
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .child(secondary_btn(
            "gf-reset-defaults",
            t("git_flow.reset_defaults"),
            p,
            cx,
            Box::new(PathFinderApp::reset_git_flow_config_defaults),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(primary_btn(
                    "m-gf-init",
                    t("common.ok"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        let mode = a.gf_cfg_mode;
                        let master = a.gf_master_input.read(cx).value().trim().to_string();
                        let develop_raw = a.gf_develop_input.read(cx).value().trim().to_string();
                        let develop = if mode == GitFlowMode::Light { master.clone() } else { develop_raw };
                        if master.is_empty() || develop.is_empty() {
                            let msg = a.t("toast.fields_required").to_string();
                            a.notify_toast(ToastKind::Warning, msg, cx);
                            return;
                        }
                        let or_def = |v: String, def: &str| {
                            if v.is_empty() { def.to_string() } else { v }
                        };
                        let cfg = GitFlowConfig {
                            mode,
                            master_branch: master,
                            develop_branch: develop,
                            remote: or_def(a.gf_cfg_remote.trim().to_string(), "origin"),
                            feature_prefix: or_def(
                                a.gf_feature_input.read(cx).value().trim().to_string(),
                                "feature/",
                            ),
                            release_prefix: or_def(
                                a.gf_release_input.read(cx).value().trim().to_string(),
                                "release/",
                            ),
                            hotfix_prefix: or_def(
                                a.gf_hotfix_input.read(cx).value().trim().to_string(),
                                "hotfix/",
                            ),
                            support_prefix: or_def(
                                a.gf_support_input.read(cx).value().trim().to_string(),
                                "support/",
                            ),
                            version_tag_prefix: a.gf_version_tag_input.read(cx).value().trim().to_string(),
                        };
                        let cfg_saved = cfg.clone();
                        let busy = a.t("busy.git_flow_init").to_string();
                        let ok = a.t("toast.git_flow_init").to_string();
                        a.modal = ActiveModal::None;
                        a.run_async_git_op_with_callback(
                            busy,
                            ok,
                            move |repo| repo.git_flow_init(&cfg),
                            Some(Box::new(move |app, cx| {
                                if let Some(tab) = app.active_tab_mut() {
                                    tab.git_flow_cfg = Some(cfg_saved);
                                }
                                cx.notify();
                            })),
                            cx,
                        );
                    }),
                ))
                .child(secondary_btn(
                    "m-cancel",
                    t("common.cancel"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.modal = ActiveModal::None;
                        cx.notify();
                    }),
                )),
        )
}
