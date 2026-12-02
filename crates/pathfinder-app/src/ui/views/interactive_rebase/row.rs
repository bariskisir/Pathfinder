use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::pill_btn;
use gpui_kit::{
    Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{RebaseAction, RebaseTodoItem};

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
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let mut act_row = div().flex().items_center().gap(px(4.0));
    let sh_for_reword = item.short_hash.clone();
    let cur_msg = item
        .new_message
        .clone()
        .unwrap_or_else(|| item.subject.clone());
    let needs_msg = matches!(item.action, RebaseAction::Reword | RebaseAction::Squash);

    for a in ALL_ACTIONS {
        let on = item.action == a;
        let sh_a = sh_for_reword.clone();
        let msg_a = cur_msg.clone();
        act_row = act_row.child(pill_btn(
            SharedString::from(format!("ir-a-{idx}-{:?}", a)),
            a.keyword(),
            if on {
                if a == RebaseAction::Drop {
                    color_to_hsla(p.error_fg)
                } else {
                    accent
                }
            } else {
                color_to_hsla(p.widget_bg)
            },
            if on { accent_fg } else { muted },
            cx.listener(move |this, _, w, cx| {
                this.set_rebase_action(idx, a, cx);
                if a == RebaseAction::Reword {
                    this.open_modal_with_defaults(
                        ActiveModal::RebaseReword {
                            item_idx: idx,
                            short_hash: sh_a.clone(),
                        },
                        ("New commit message", &msg_a),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }
            }),
        ));
    }

    let sh_btn = sh_for_reword.clone();
    let msg_btn = cur_msg.clone();
    let edited_suffix = cat.t("irebase.edited_suffix");
    let display_subject = item
        .new_message
        .as_deref()
        .map(|m| format!("{m} ({edited_suffix})"))
        .unwrap_or(item.subject);
    let edit_msg_lbl = cat.t("irebase.edit_msg").to_string();

    div()
        .p(px(8.0))
        .rounded(px(5.0))
        .bg(color_to_hsla(p.sidebar_bg))
        .border_1()
        .border_color(border)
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
                .child(
                    div()
                        .font_family("Consolas")
                        .text_color(accent)
                        .child(item.short_hash),
                )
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
                            this.open_modal_with_defaults(
                                ActiveModal::RebaseReword {
                                    item_idx: idx,
                                    short_hash: sh_btn.clone(),
                                },
                                ("New commit message", &msg_btn),
                                ("", ""),
                                ("", ""),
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
