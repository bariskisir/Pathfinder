use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::{CommitEntry, CommitSignatureInfo};
use crate::state::{PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::format_human_date;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder as _, px, rems,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_commit_card(
    selected_hash: Option<&str>,
    selected_commit: Option<&CommitEntry>,
    commit_sig: Option<&CommitSignatureInfo>,
    commit_note: Option<&str>,
    date_fmt: &str,
    time_fmt: &str,
    verbose_dates: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.border);

    let mut body = div()
        .id("lg-commit-card-scroll")
        .flex_1()
        .w_full()
        .overflow_y_scrollbar()
        .px(px(8.0))
        .py(px(5.0))
        .text_size(rems(0.6875))
        .text_color(fg)
        .flex()
        .flex_col()
        .gap(px(2.0));

    if let Some(cm) = selected_commit {
        let full_hash = cm.hash.clone();
        let date_str = format_human_date(cm.author_timestamp, date_fmt, time_fmt, verbose_dates);
        let sig_badge = commit_sig.and_then(|s| match s.status_code.as_str() {
            "G" => Some(cat.tf("log.sig_valid", &[("signer", &s.signer)])),
            "U" => Some(cat.tf("log.sig_untrusted", &[("signer", &s.signer)])),
            "B" => Some(cat.t("log.sig_bad").to_string()),
            _ => None,
        });

        let mut parents_row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(4.0))
            .min_w(px(0.))
            .text_size(rems(0.6875))
            .text_color(muted)
            .child(div().text_color(muted).child("·"))
            .child(cat.t("commit_card.parent").to_string());
        for (p_idx, parent_hash) in cm.parents.iter().enumerate() {
            let ph = parent_hash.clone();
            let short_p = crate::foundation::truncate_chars(parent_hash, 8).to_string();
            parents_row = parents_row.child(
                div()
                    .id(SharedString::from(format!("lg-parent-{p_idx}")))
                    .debug_selector(move || format!("lg-parent-{p_idx}"))
                    .text_color(accent)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_commit_async(ph.clone(), cx);
                    }))
                    .child(short_p),
            );
        }

        let identity = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_x(px(5.))
            .gap_y(px(1.0))
            .child(div().flex_shrink_0().text_color(muted).child(cat.t("commit_card.commit").to_string()))
            .child(
                div()
                    .id("lg-commit-sha-copy")
                    .debug_selector(|| "lg-commit-sha-copy".to_string())
                    .flex_shrink_0()
                    .text_color(accent)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(full_hash.clone()));
                        let msg = this.tf("toast.copied", &[("value", &full_hash)]);
                        this.notify_toast(ToastKind::Info, msg, cx);
                    }))
                    .child(cm.short_hash.clone()),
            )
            .when(!cm.parents.is_empty(), |el| el.child(parents_row))
            .child(div().flex_1().min_w(px(64.)).text_right().truncate().text_color(muted).child(date_str));
        body = body
            .child(identity)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(div().text_color(muted).child(cat.t("commit_card.by").to_string()))
                    .child(div().truncate().child(cm.author_name.clone()))
                    .child(div().flex_1().truncate().text_color(muted).child(format!("<{}>", cm.author_email))),
            )
            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).child(cm.subject.clone()))
            .when_some(sig_badge, |el, badge| {
                el.child(
                    div()
                        .text_color(if commit_sig.is_some_and(|sig| sig.status_code == "G") {
                            color_to_hsla(p.git_added)
                        } else {
                            fg
                        })
                        .child(badge),
                )
            })
            .when_some(commit_note, |el, note| {
                el.child(
                    div()
                        .p(px(5.0))
                        .rounded(px(3.0))
                        .bg(color_to_hsla(p.widget_bg))
                        .text_xs()
                        .text_color(fg)
                        .child(format!("{}: {note}", cat.t("journal.note"))),
                )
            })
            .when(!cm.body.is_empty(), |el| el.child(div().text_xs().text_color(muted).child(cm.body.clone())));
    } else if selected_hash.is_some() {
        body = body.child(div().text_xs().text_color(muted).child(cat.t("log.loading_details").to_string()));
    }

    div()
        .id("lg-commit-card")
        .debug_selector(|| "lg-commit-card".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .border_b_1()
        .border_color(border)
        .child(body)
}
