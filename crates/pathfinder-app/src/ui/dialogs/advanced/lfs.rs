use super::lfs_actions::render_lfs_action_bar;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::modal_field;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{LfsLockInfo, LfsStatusInfo};

pub(super) fn render_lfs_manager(
    app: &mut PathFinderApp,
    status: LfsStatusInfo,
    locks: Vec<LfsLockInfo>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let err_fg = color_to_hsla(p.error_fg);
    let ok_fg = color_to_hsla(p.git_added);

    let untrack_lbl = t("lfs.untrack");
    let mut plist = div().flex().flex_col().gap(px(3.0));
    for (i, pat) in status.tracked_patterns.iter().enumerate() {
        let pat_rm = pat.clone();
        plist = plist.child(
            div()
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(3.0))
                .bg(btn_bg)
                .flex()
                .justify_between()
                .text_xs()
                .child(pat.clone())
                .child(
                    div()
                        .id(SharedString::from(format!("lfs-untr-{i}")))
                        .cursor_pointer()
                        .text_color(err_fg)
                        .on_click(cx.listener(move |this, _, w, cx| {
                            let pat = pat_rm.clone();
                            let wh = w.window_handle();
                            let busy = this.t("busy.lfs_untrack").to_string();
                            let ok = this.t("toast.lfs_untracked").to_string();
                            this.run_async_git_op_with_callback(
                                busy,
                                ok,
                                move |repo| repo.lfs_untrack(&pat),
                                Some(Box::new(move |app, cx| {
                                    app.defer_in_window(
                                        wh,
                                        crate::state::PathFinderApp::open_lfs_manager,
                                        cx,
                                    );
                                })),
                                cx,
                            );
                        }))
                        .child(untrack_lbl.clone()),
                ),
        );
    }
    let ver_s = status
        .version
        .as_deref()
        .map(ToString::to_string)
        .unwrap_or_else(|| t("lfs.not_installed"));
    let pat_cnt = status.tracked_patterns.len().to_string();
    let lock_cnt = locks.len().to_string();
    (
        t("dialog.lfs_title"),
        580.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .text_xs()
            .child(
                div()
                    .text_color(if status.installed { ok_fg } else { muted })
                    .child(cat.tf(
                        "lfs.summary",
                        &[
                            ("version", &ver_s),
                            ("patterns", &pat_cnt),
                            ("locks", &lock_cnt),
                        ],
                    )),
            )
            .child(plist)
            .child(modal_field(
                t("field.lfs_pattern"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("field.lfs_lock_path"),
                &app.modal_input_2,
                muted,
            ))
            .child(render_lfs_action_bar(&cat, p, cx))
            .into_any_element(),
    )
}
