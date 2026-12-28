use crate::foundation::PathFinderPalette;
use crate::state::{Integration, IntegrationAction, PathFinderApp, RevisionPicker};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::secondary_btn;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

pub(super) fn render(
    app: &PathFinderApp,
    picker: &RevisionPicker,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let actions: &[_] = match picker.operation {
        Integration::Merge => &[
            ("m-merge-ok", "integration.commit", Some(IntegrationAction::MergeCommit)),
            ("m-merge-worktree", "integration.worktree", Some(IntegrationAction::WorkingTree)),
            ("m-merge-squash", "integration.squash", Some(IntegrationAction::Squash)),
        ],
        Integration::Rebase => &[("m-rebase-ok", "toolbar.rebase", Some(IntegrationAction::Rebase))],
        Integration::Checkout => &[("select-checkout", "common.checkout", None)],
        Integration::ResetAdvanced => &[("select-reset-advanced", "menu.local.reset_advanced", None)],
        Integration::Reset => &[("select-reset", "common.reset", None)],
        Integration::CherryPick => &[("select-pick", "journal.cherry_pick", None)],
        Integration::Revert => &[("select-revert", "dialog.revert_title", None)],
    };
    let mut bar = div().flex().flex_wrap().items_center().justify_end().gap(px(10.)).flex_shrink_0();
    if picker.operation == Integration::Checkout {
        bar = bar.child(secondary_btn(
            "checkout-manual",
            app.t("field.target_ref").to_string(),
            p,
            cx,
            Box::new(|a, w, cx| a.open_modal(crate::state::ActiveModal::CheckoutRef, &[], w, cx)),
        ));
    }
    if picker.has_more {
        bar = bar
            .child(secondary_btn(
                "revision-more",
                app.t(if picker.loading { "common.loading" } else { "integration.more" }).to_string(),
                p,
                cx,
                Box::new(|a, _, cx| a.load_more_revisions(cx)),
            ))
            .child(div().flex_1());
    }
    let hover = color_to_hsla(p.list_hover_bg);
    let enabled = picker.can_submit();
    for &(id, key, action) in actions {
        let primary = matches!(action, None | Some(IntegrationAction::MergeCommit | IntegrationAction::Rebase));
        bar = bar.child(
            div()
                .id(id)
                .debug_selector(move || id.to_string())
                .min_w(px(90.))
                .text_center()
                .px(px(8.))
                .py(px(5.))
                .rounded(px(2.))
                .text_xs()
                .bg(color_to_hsla(p.editor_bg))
                .border_1()
                .border_color(color_to_hsla(if primary && enabled { p.accent_blue } else { p.border }))
                .when(!enabled, |el| el.opacity(0.5))
                .when(enabled, |el| {
                    el.cursor_pointer().hover(move |s| s.bg(hover)).on_click(cx.listener(move |a, _, w, cx| {
                        match action {
                            Some(action) => a.submit_integration(action, cx),
                            None => a.select_commit_target(w, cx),
                        }
                    }))
                })
                .child(app.t(key).to_string()),
        );
    }
    bar.child(secondary_btn(
        "m-cancel",
        app.t("common.cancel").to_string(),
        p,
        cx,
        Box::new(|app, _, cx| app.close_inspector_modal(cx)),
    ))
}
