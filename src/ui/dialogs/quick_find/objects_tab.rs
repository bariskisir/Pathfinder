use super::actions_tab::render_quick_find_tabs;
use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::secondary_btn;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, v_virtual_list};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, size,
};
use std::rc::Rc;

const OBJECT_HIT_ROW_HEIGHT: f32 = 26.0;

pub(crate) struct ObjectHit {
    pub kind: &'static str,
    pub primary: String,
    pub secondary: String,
    pub value: String,
}

pub(crate) fn filtered_object_hits(
    app: &PathFinderApp,
    tracked_files: &[String],
    cx: &Context<PathFinderApp>,
) -> Vec<ObjectHit> {
    let query = app.modal_input_1.read(cx).value().trim().to_lowercase();
    let mut results: Vec<ObjectHit> = Vec::new();

    for repo in app.settings.ordered_repos() {
        let path_str = repo.path.to_string_lossy().into_owned();
        if query.is_empty()
            || repo.name.to_lowercase().contains(&query)
            || path_str.to_lowercase().contains(&query)
        {
            results.push(ObjectHit {
                kind: "repo",
                primary: repo.name,
                secondary: path_str.clone(),
                value: path_str,
            });
        }
    }

    if let Some(tab) = app.active_tab() {
        for b in tab.branches.iter() {
            if query.is_empty() || b.name.to_lowercase().contains(&query) {
                results.push(ObjectHit {
                    kind: "branch",
                    primary: b.name.clone(),
                    secondary: String::new(),
                    value: b.name.clone(),
                });
            }
        }
        for tag in tab.tags.iter() {
            if query.is_empty() || tag.name.to_lowercase().contains(&query) {
                results.push(ObjectHit {
                    kind: "tag",
                    primary: tag.name.clone(),
                    secondary: String::new(),
                    value: tag.name.clone(),
                });
            }
        }
        for row in tab.journal.iter().take(40) {
            let c = &row.commit;
            if query.is_empty()
                || c.short_hash.to_lowercase().contains(&query)
                || c.subject.to_lowercase().contains(&query)
            {
                results.push(ObjectHit {
                    kind: "commit",
                    primary: c.short_hash.clone(),
                    secondary: c.subject.clone(),
                    value: c.hash.clone(),
                });
            }
        }
    }
    for path in tracked_files {
        if results.len() >= 60 {
            break;
        }
        if query.is_empty() || path.to_lowercase().contains(&query) {
            let (name, dir) = match path.rsplit_once('/') {
                Some((d, f)) => (f.to_string(), d.to_string()),
                None => (path.clone(), String::new()),
            };
            results.push(ObjectHit { kind: "file", primary: name, secondary: dir, value: path.clone() });
        }
    }
    results.truncate(50);
    results
}

pub(super) fn render(
    app: &mut PathFinderApp,
    tracked_files: &[String],
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let results = filtered_object_hits(app, tracked_files, cx);
    let scroll = app.quick_find_scroll.clone();
    let list_el: AnyElement = if results.is_empty() {
        div()
            .id("find-obj-list")
            .debug_selector(|| "find-obj-list".to_string())
            .w_full()
            .border_1()
            .border_color(border)
            .rounded(px(4.0))
            .p(px(12.0))
            .text_xs()
            .text_color(muted)
            .child(t("palette.no_matches"))
            .into_any_element()
    } else {
        let len = results.len();
        let list_h = (len as f32 * OBJECT_HIT_ROW_HEIGHT).clamp(OBJECT_HIT_ROW_HEIGHT, 340.0);
        let hits_rc = Rc::new(results);
        let row_sizes = Rc::new(vec![size(px(0.0), px(OBJECT_HIT_ROW_HEIGHT)); len]);
        let vlist = v_virtual_list(cx.entity(), "find-obj-vlist", row_sizes, move |this, range, _, cx| {
            let p = this.palette.clone();
            let cat_v = this.catalog.clone();
            let fg = color_to_hsla(p.editor_fg);
            let muted = color_to_hsla(p.muted_fg);
            let border = color_to_hsla(p.border);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let sel_idx = this.quick_find_selected_idx.min(hits_rc.len().saturating_sub(1));
            let end = range.end.min(hits_rc.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (idx, hit) in hits_rc.iter().enumerate().take(end).skip(range.start) {
                let on = idx == sel_idx;
                let kind = hit.kind;
                let val = hit.value.clone();
                let badge = match kind {
                    "repo" => cat_v.t("palette.kind_repo").to_string(),
                    "branch" => cat_v.t("palette.kind_branch").to_string(),
                    "tag" => cat_v.t("palette.kind_tag").to_string(),
                    "commit" => cat_v.t("palette.kind_commit").to_string(),
                    _ => cat_v.t("palette.kind_file").to_string(),
                };
                out.push(
                    div()
                        .id(SharedString::from(format!("find-obj-{idx}")))
                        .debug_selector(move || format!("find-obj-{idx}"))
                        .w_full()
                        .h(px(OBJECT_HIT_ROW_HEIGHT))
                        .pl(px(10.0))
                        .pr(px(16.0))
                        .border_b_1()
                        .border_color(border.opacity(0.45))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .cursor_pointer()
                        .text_xs()
                        .bg(if on { sel_bg } else { gpui_kit::transparent_black() })
                        .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_object_target(kind, val.clone(), cx);
                        }))
                        .child(div().flex_shrink_0().text_color(if on { sel_fg } else { muted }).child(badge))
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if on { sel_fg } else { fg })
                                .child(hit.primary.clone()),
                        )
                        .when(!hit.secondary.is_empty(), |el| {
                            el.child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_color(if on { sel_fg } else { muted })
                                    .child(format!("– {}", hit.secondary)),
                            )
                        }),
                );
            }
            out
        })
        .track_scroll(&scroll);
        div()
            .id("find-obj-list")
            .debug_selector(|| "find-obj-list".to_string())
            .relative()
            .w_full()
            .h(px(list_h))
            .overflow_hidden()
            .border_1()
            .border_color(border)
            .rounded(px(4.0))
            .child(vlist)
            .vertical_scrollbar(&scroll)
            .into_any_element()
    };

    (
        t("palette.object_title"),
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(render_quick_find_tabs(false, p, &cat, cx))
            .child(Input::new(&app.modal_input_1).small())
            .child(list_el)
            .child(div().flex().justify_end().child(secondary_btn(
                "find-obj-close",
                t("common.close"),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            )))
            .into_any_element(),
    )
}
