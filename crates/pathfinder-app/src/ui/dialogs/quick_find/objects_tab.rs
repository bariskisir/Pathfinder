//! Quick-Find `Objects` tab (`Find Object...`, `Ctrl+Alt+P`) searching bookmarked
//! Repositories, Branches, Tags, Commits, and Tracked Files with one-click switching
//! to the `Actions` tab.

use super::actions_tab::render_quick_find_tabs;
use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::secondary_btn;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::FontWeight;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::px;
use pathfinder_core::PathFinderPalette;

struct ObjectHit {
    kind: &'static str,
    primary: String,
    secondary: String,
    value: String,
}

pub(super) fn render(
    app: &mut PathFinderApp,
    tracked_files: &[String],
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);

    let query = app.modal_input_1.read(cx).value().trim().to_lowercase();
    let mut results: Vec<ObjectHit> = Vec::new();

    // Repositories first (matches quick-jump Repositories list with path detail)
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
            results.push(ObjectHit {
                kind: "file",
                primary: name,
                secondary: dir,
                value: path.clone(),
            });
        }
    }
    results.truncate(50);

    let mut list = div()
        .id("find-obj-list")
        .debug_selector(|| "find-obj-list".to_string())
        .w_full()
        .max_h(px(340.0))
        .overflow_y_scrollbar()
        .border_1()
        .border_color(border)
        .rounded(px(4.0))
        .flex()
        .flex_col();

    if results.is_empty() {
        list = list.child(
            div()
                .p(px(12.0))
                .text_xs()
                .text_color(muted)
                .child(t("palette.no_matches")),
        );
    } else {
        for (idx, hit) in results.into_iter().enumerate() {
            let kind = hit.kind;
            let val = hit.value;
            let badge = match kind {
                "repo" => t("palette.kind_repo"),
                "branch" => t("palette.kind_branch"),
                "tag" => t("palette.kind_tag"),
                "commit" => t("palette.kind_commit"),
                _ => t("palette.kind_file"),
            };
            list = list.child(
                div()
                    .id(SharedString::from(format!("find-obj-{idx}")))
                    .debug_selector(move || format!("find-obj-{idx}"))
                    .w_full()
                    .h(px(26.0))
                    .pl(px(10.0))
                    .pr(px(16.0))
                    .border_b_1()
                    .border_color(border.opacity(0.45))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .text_xs()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_object_target(kind, val.clone(), cx);
                    }))
                    .child(div().flex_shrink_0().text_color(muted).child(badge))
                    .child(
                        div()
                            .flex_shrink_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(hit.primary),
                    )
                    .when(!hit.secondary.is_empty(), |el| {
                        el.child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(muted)
                                .child(format!("– {}", hit.secondary)),
                        )
                    }),
            );
        }
    }

    (
        t("palette.object_title"),
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(render_quick_find_tabs(false, p, &cat, cx))
            .child(Input::new(&app.modal_input_1).small())
            .child(list)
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
