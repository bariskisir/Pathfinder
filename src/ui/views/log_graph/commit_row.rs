use super::canvas::paint_graph_lane_cell;
use crate::foundation::PathFinderPalette;
use crate::git::GraphRow;
use crate::git::RefKind;
use crate::state::FocusedPane;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::format_human_date;
use crate::ui::format::format_subject_inline;
use crate::ui::format::render_author_monogram;
use gpui_kit::ClickEvent;
use gpui_kit::Context;
use gpui_kit::Div;
use gpui_kit::FontWeight;
use gpui_kit::InteractiveElement;
use gpui_kit::MouseButton;
use gpui_kit::MouseDownEvent;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::Stateful;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::px;
use gpui_kit::rems;

pub(crate) struct CommitGraphRowParams<'a> {
    pub row_id_prefix: &'static str,
    pub idx: usize,
    pub row: &'a GraphRow,
    pub is_selected: bool,
    pub ahead_count: usize,
    pub row_height: f32,
    pub focused_pane: Option<FocusedPane>,
    pub date_fmt: &'a str,
    pub time_fmt: &'a str,
    pub verbose_dates: bool,
    pub palette: &'a PathFinderPalette,
}

pub(crate) fn render_commit_graph_row(
    params: CommitGraphRowParams<'_>,
    cx: &mut Context<PathFinderApp>,
) -> Stateful<Div> {
    let p = params.palette;
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let row_border = color_to_hsla(p.border).opacity(0.35);

    let row = params.row;
    let c = &row.commit;
    let is_sel = params.is_selected;
    let index = params.idx;
    let hash_click = c.hash.clone();
    let hash_ctx = c.hash.clone();
    let short_ctx = c.short_hash.clone();
    let subj_ctx = c.subject.clone();
    let row_clone = row.clone();
    let palette_canvas = p.clone();
    let graph_w = ((row.max_lanes.max(2) as f32) * 14.0 + 16.0).min(180.0);

    let date_str = format_human_date(c.author_timestamp, params.date_fmt, params.time_fmt, params.verbose_dates);

    let mut ref_pills = div().flex().items_center().gap(px(4.0)).flex_shrink_0();
    for r in &c.refs {
        match r.kind {
            RefKind::Head | RefKind::LocalBranch => {
                let pill_bg = color_to_hsla(p.graph_ref_local);
                let label = if r.is_current && params.ahead_count > 0 {
                    format!("+{} ▶ {}", params.ahead_count, r.name)
                } else if r.is_current {
                    format!("▶ {}", r.name)
                } else {
                    r.name.clone()
                };
                ref_pills = ref_pills.child(
                    div()
                        .px(px(5.0))
                        .py(px(0.5))
                        .rounded(px(3.0))
                        .bg(pill_bg)
                        .text_color(gpui_kit::white())
                        .text_size(rems(0.6875))
                        .font_weight(FontWeight::SEMIBOLD)
                        .whitespace_nowrap()
                        .child(label),
                );
            }
            RefKind::RemoteBranch => {
                let rem_col = color_to_hsla(p.graph_ref_remote);
                let mut rem_bg = rem_col;
                rem_bg.a = 0.18;
                ref_pills = ref_pills.child(
                    div()
                        .px(px(5.0))
                        .py(px(0.5))
                        .rounded(px(3.0))
                        .bg(rem_bg)
                        .border_1()
                        .border_color(rem_col)
                        .text_color(if is_sel { sel_fg } else { fg })
                        .text_size(rems(0.6875))
                        .whitespace_nowrap()
                        .child(r.name.clone()),
                );
            }
            RefKind::Tag => {
                let tag_col = color_to_hsla(p.graph_ref_base);
                let mut tag_bg = tag_col;
                tag_bg.a = 0.22;
                ref_pills = ref_pills.child(
                    div()
                        .px(px(5.0))
                        .py(px(0.5))
                        .rounded(px(3.0))
                        .bg(tag_bg)
                        .border_1()
                        .border_color(tag_col)
                        .text_color(if is_sel { sel_fg } else { tag_col })
                        .text_size(rems(0.6875))
                        .whitespace_nowrap()
                        .child(format!("‹ {}", r.name)),
                );
            }
        }
    }

    let row_id = format!("{}-{}", params.row_id_prefix, params.idx);
    let row_dbg = row_id.clone();
    let author_dbg = format!("{row_id}-author");
    let date_dbg = format!("{row_id}-date");

    div()
        .id(SharedString::from(row_id))
        .debug_selector(move || row_dbg)
        .h(px(params.row_height))
        .w_full()
        .pl(px(6.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .cursor_pointer()
        .text_xs()
        .border_b_1()
        .border_color(row_border)
        .bg(if is_sel { sel_bg } else { bg })
        .text_color(if is_sel { sel_fg } else { fg })
        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
        .map(|el| match params.focused_pane {
            Some(focused_pane) => el
                .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                    this.handle_commit_row_click(hash_click.clone(), focused_pane, evt, w, cx);
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                        cx.stop_propagation();
                        this.handle_commit_row_right_click(
                            hash_ctx.clone(),
                            short_ctx.clone(),
                            subj_ctx.clone(),
                            focused_pane,
                            evt.position,
                            w,
                            cx,
                        );
                    }),
                ),
            None => el.on_click(cx.listener(move |this, evt: &ClickEvent, _, cx| {
                let mods = evt.modifiers();
                this.select_revision(index, mods.shift, mods.control || mods.platform, cx);
            })),
        })
        .child(div().w(px(graph_w)).h_full().flex_shrink_0().child(paint_graph_lane_cell(
            row_clone,
            palette_canvas,
            is_sel,
        )))
        .when(!c.refs.is_empty(), |el| el.child(ref_pills))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .when(c.refs.iter().any(|r| r.is_current), |el| el.font_weight(FontWeight::SEMIBOLD))
                .child(format_subject_inline(&c.subject)),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().debug_selector(move || author_dbg).flex_shrink_0().child(render_author_monogram(
                    &c.author_name,
                    16.0,
                    p,
                )))
                .child(
                    div()
                        .debug_selector(move || date_dbg)
                        .w(px(110.0))
                        .text_right()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(rems(0.6875))
                        .text_color(if is_sel { sel_fg } else { muted })
                        .child(date_str),
                ),
        )
}
