mod actions;
mod history;

use crate::assets::PathfinderIcon;
use crate::foundation::PathFinderPalette;
use crate::state::{Integration, PathFinderApp, RevisionPicker};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::pf_icon;
use gpui_kit::component::{Sizable, input::Input};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    px, rems,
};

pub(super) fn render(
    app: &PathFinderApp,
    picker: &RevisionPicker,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let (title, hint, icon, width) = match picker.operation {
        Integration::Merge => ("toolbar.merge", "integration.merge_hint", PathfinderIcon::Merge, 860.0),
        Integration::Rebase => ("toolbar.rebase", "integration.rebase_hint", PathfinderIcon::Rebase, 1000.0),
        Integration::Checkout => {
            ("dialog.checkout_ref_title", "integration.checkout_hint", PathfinderIcon::Branch, 860.0)
        }
        Integration::ResetAdvanced => {
            ("dialog.reset_branch_title", "integration.reset_hint", PathfinderIcon::Discard, 860.0)
        }
        Integration::Reset => ("dialog.reset_title", "integration.reset_hint", PathfinderIcon::Discard, 860.0),
        Integration::CherryPick => {
            ("dialog.cherry_pick_title", "integration.pick_hint", PathfinderIcon::GitFork, 860.0)
        }
        Integration::Revert => ("dialog.revert_title", "integration.revert_hint", PathfinderIcon::Discard, 860.0),
    };
    let title = app.t(title).to_owned();
    let heading = div()
        .flex()
        .items_center()
        .justify_between()
        .flex_shrink_0()
        .p(px(12.))
        .pb(px(18.))
        .gap(px(10.))
        .bg(color_to_hsla(p.editor_bg))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .flex_1()
                .child(div().text_size(rems(1.25)).child(title.clone()))
                .child(div().pl(px(20.)).text_sm().child(app.t(hint).to_string())),
        )
        .child(pf_icon(icon, 28., color_to_hsla(p.accent_blue)));
    let body = div().size_full().flex().flex_col().text_color(color_to_hsla(p.editor_fg)).child(heading).child(
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .p(px(12.))
            .gap(px(9.))
            .child(filter_bar(app, picker, p, cx))
            .child(history::render(app, picker, p, cx))
            .child(actions::render(app, picker, p, cx)),
    );
    (title, width, body.into_any_element())
}

fn filter_bar(
    app: &PathFinderApp,
    picker: &RevisionPicker,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let active = color_to_hsla(p.list_active_selection_bg);
    let border = color_to_hsla(p.border);
    let toggle = |id: &'static str, label: String, on: bool| {
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(7.))
            .py(px(4.))
            .rounded(px(2.))
            .border_1()
            .border_color(if on { color_to_hsla(p.accent_blue) } else { border })
            .bg(if on { active } else { color_to_hsla(p.editor_bg) })
            .text_color(color_to_hsla(if on { p.list_active_selection_fg } else { p.editor_fg }))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .text_xs()
            .child(label)
    };
    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(7.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(4.))
                .child(pf_icon(PathfinderIcon::Search, 14., muted))
                .child(
                    div()
                        .flex_1()
                        .debug_selector(|| "revision-filter".into())
                        .child(Input::new(&app.revision_filter).small()),
                ),
        )
        .child(
            toggle("revision-regex", ".*".into(), picker.regex)
                .on_click(cx.listener(|app, _, _, cx| app.toggle_revision_regex(cx))),
        )
        .child(
            toggle("revision-branches", format!("{}...", app.t("pane.branches")), picker.branches_only)
                .on_click(cx.listener(|app, _, _, cx| app.toggle_branch_tips(cx))),
        )
}
