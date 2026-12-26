use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::{RebaseAction, RebaseTodoItem};
use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};

const ALL_ACTIONS: [RebaseAction; 6] = [
    RebaseAction::Pick,
    RebaseAction::Reword,
    RebaseAction::Edit,
    RebaseAction::Squash,
    RebaseAction::Fixup,
    RebaseAction::Drop,
];

pub(super) fn render_rebase_row(
    idx: usize,
    item: RebaseTodoItem,
    is_selected: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut act_row = div().flex().items_center().gap(px(4.0));
    let sh_for_reword = item.short_hash.clone();
    let cur_msg = item.new_message.clone().unwrap_or_else(|| item.subject.clone());
    let needs_msg = matches!(item.action, RebaseAction::Reword | RebaseAction::Squash);

    for a in ALL_ACTIONS {
        let on = item.action == a;
        let sh_a = sh_for_reword.clone();
        let msg_a = cur_msg.clone();
        act_row = act_row.child(pill_btn(
            SharedString::from(format!("ir-a-{idx}-{a:?}")),
            a.keyword(),
            if on {
                if a == RebaseAction::Drop { color_to_hsla(p.error_fg) } else { accent }
            } else {
                color_to_hsla(p.widget_bg)
            },
            if on { accent_fg } else { muted },
            cx.listener(move |this, _, w, cx| {
                this.set_rebase_action(idx, a, cx);
                if a == RebaseAction::Reword {
                    this.open_modal(
                        ActiveModal::RebaseReword { item_idx: idx, short_hash: sh_a.clone() },
                        &[&msg_a],
                        w,
                        cx,
                    );
                }
            }),
        ));
    }

    let sh_btn = sh_for_reword;
    let msg_btn = cur_msg;
    let edited_suffix = cat.t("irebase.edited_suffix");
    let display_subject =
        item.new_message.as_deref().map(|m| format!("{m} ({edited_suffix})")).unwrap_or(item.subject);
    let edit_msg_lbl = cat.t("irebase.edit_msg").to_string();

    div()
        .id(SharedString::from(format!("ir-row-{idx}")))
        .debug_selector(move || format!("ir-row-{idx}"))
        .flex_shrink_0()
        .p(px(8.0))
        .rounded(px(5.0))
        .bg(if is_selected { sel_bg } else { color_to_hsla(p.sidebar_bg) })
        .hover(move |s| if is_selected { s.bg(sel_bg) } else { s.bg(hover) })
        .border_1()
        .border_color(if is_selected { accent } else { border })
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, w, cx| {
            this.focus_special_view_root(w, cx);
            if let Some(tab) = this.active_tab_mut()
                && let ActiveSpecialView::InteractiveRebase { selected_idx, .. } = &mut tab.special_view
            {
                *selected_idx = Some(idx);
            }
            cx.notify();
        }))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .text_xs()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().text_color(accent).child(item.short_hash))
                .child(div().text_color(fg).child(display_subject)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .when(needs_msg, |el| {
                    el.child(pill_btn(
                        SharedString::from(format!("ir-editmsg-{idx}")),
                        edit_msg_lbl,
                        color_to_hsla(p.widget_bg),
                        accent,
                        cx.listener(move |this, _, w, cx| {
                            this.open_modal(
                                ActiveModal::RebaseReword { item_idx: idx, short_hash: sh_btn.clone() },
                                &[&msg_btn],
                                w,
                                cx,
                            );
                        }),
                    ))
                })
                .child(act_row)
                .child(pill_btn(
                    SharedString::from(format!("ir-up-{idx}")),
                    "↑",
                    color_to_hsla(p.widget_bg),
                    fg,
                    cx.listener(move |this, _, _, cx| this.move_rebase_item(idx, -1, cx)),
                ))
                .child(pill_btn(
                    SharedString::from(format!("ir-dn-{idx}")),
                    "↓",
                    color_to_hsla(p.widget_bg),
                    fg,
                    cx.listener(move |this, _, _, cx| this.move_rebase_item(idx, 1, cx)),
                )),
        )
}
