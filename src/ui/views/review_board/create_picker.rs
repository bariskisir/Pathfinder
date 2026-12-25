use crate::assets::PathfinderIcon;
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewBoardState, ReviewBranchPickerKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::pf_icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    div, px,
};

pub(super) fn collect_repo_choices(state: &ReviewBoardState) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = state
        .create_pr_repos
        .iter()
        .map(|r| (r.project_path.clone(), format!("{} ({})", r.project_path, r.remote_name)))
        .collect();
    if out.is_empty()
        && let Some(t) = state.target.as_ref()
    {
        out.push((t.project_path.clone(), format!("{} ({})", t.project_path, t.remote_name)));
    }
    out
}

pub(super) fn collect_branch_choices(
    app: &PathFinderApp,
    state: &ReviewBoardState,
    repo_path: &str,
    is_source: bool,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut push_unique = |name: String| {
        if !name.is_empty() && !out.iter().any(|(v, _)| v == &name) {
            out.push((name.clone(), name));
        }
    };

    let remote_name = state
        .create_pr_repos
        .iter()
        .find(|r| r.project_path.eq_ignore_ascii_case(repo_path))
        .map(|r| r.remote_name.as_str());

    let cached_remote = state
        .create_pr_remote_branches
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(repo_path))
        .map(|(_, v)| v.as_slice())
        .unwrap_or(&[]);

    let tab = app.active_tab();
    let mut local_branches = Vec::new();
    let mut matching_tracking = Vec::new();
    let mut other_tracking = Vec::new();
    if let Some(tab) = tab {
        for br in tab.branches.iter() {
            if !br.is_remote {
                local_branches.push(br.name.clone());
            } else if let Some((rem, short)) = br.name.split_once('/')
                && short != "HEAD"
            {
                if remote_name.is_some_and(|r| r.eq_ignore_ascii_case(rem)) {
                    matching_tracking.push(short.to_string());
                } else {
                    other_tracking.push(short.to_string());
                }
            }
        }
    }

    if is_source {
        for b in local_branches {
            push_unique(b);
        }
        for b in cached_remote {
            push_unique(b.clone());
        }
        for b in matching_tracking.into_iter().chain(other_tracking) {
            push_unique(b);
        }
    } else {
        for pref in ["main", "master", "develop"] {
            if cached_remote.iter().any(|b| b == pref)
                || matching_tracking.iter().any(|b| b == pref)
                || local_branches.iter().any(|b| b == pref)
            {
                push_unique(pref.to_string());
            }
        }
        for b in cached_remote {
            push_unique(b.clone());
        }
        for b in matching_tracking.into_iter().chain(local_branches).chain(other_tracking) {
            push_unique(b);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_choice_dropdown(
    btn_id: &'static str,
    opt_prefix: &'static str,
    kind: ReviewBranchPickerKind,
    icon: PathfinderIcon,
    label: String,
    selected_value: String,
    selected_display: String,
    empty_text: String,
    is_open: bool,
    choices: &[(String, String)],
    scroll: &gpui_kit::ScrollHandle,
    p: &crate::foundation::PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let widget_bg = color_to_hsla(p.widget_bg);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let menu_bg = color_to_hsla(p.menu_bg);

    let shown = if selected_display.is_empty() { empty_text.clone() } else { selected_display };
    let mut col =
        div().w_full().flex().flex_col().gap(px(3.0)).child(div().text_xs().text_color(muted).child(label)).child(
            div()
                .id(btn_id)
                .debug_selector(move || btn_id.to_string())
                .h(px(26.0))
                .px(px(8.0))
                .rounded(px(4.0))
                .bg(widget_bg)
                .border_1()
                .border_color(if is_open { accent } else { border })
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .text_xs()
                .text_color(fg)
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(tab) = this.active_tab_mut()
                        && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                    {
                        st.create_pr_picker = if st.create_pr_picker == Some(kind) { None } else { Some(kind) };
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .overflow_hidden()
                        .child(pf_icon(icon, 12.0, accent))
                        .child(div().flex_1().min_w(px(0.0)).overflow_hidden().whitespace_nowrap().child(shown)),
                )
                .child(div().text_color(muted).child("▾")),
        );

    if is_open {
        let mut inner = div()
            .id(SharedString::from(format!("{opt_prefix}-scroll")))
            .max_h(px(150.0))
            .overflow_y_scroll()
            .track_scroll(scroll)
            .p(px(3.0))
            .flex()
            .flex_col()
            .gap(px(1.0));
        if choices.is_empty() {
            inner = inner.child(div().px(px(8.0)).py(px(5.0)).text_xs().text_color(muted).child(empty_text));
        } else {
            for (idx, (val, disp)) in choices.iter().enumerate() {
                let val_sel = val.clone();
                let active = val.eq_ignore_ascii_case(&selected_value);
                let opt_id = format!("{opt_prefix}-{idx}");
                let opt_dbg = opt_id.clone();
                inner = inner.child(
                    div()
                        .id(SharedString::from(opt_id))
                        .debug_selector(move || opt_dbg)
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .text_xs()
                        .bg(if active { accent } else { gpui_kit::transparent_black() })
                        .text_color(if active { accent_fg } else { fg })
                        .hover(move |s| if active { s } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, _, _, cx| match kind {
                            ReviewBranchPickerKind::SourceRepo => {
                                this.select_create_pr_repo(true, val_sel.clone(), cx);
                            }
                            ReviewBranchPickerKind::TargetRepo => {
                                this.select_create_pr_repo(false, val_sel.clone(), cx);
                            }
                            ReviewBranchPickerKind::SourceBranch | ReviewBranchPickerKind::TargetBranch => {
                                if let Some(tab) = this.active_tab_mut()
                                    && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                                {
                                    if kind == ReviewBranchPickerKind::SourceBranch {
                                        st.create_pr_source = val_sel.clone();
                                    } else {
                                        st.create_pr_target = val_sel.clone();
                                    }
                                    st.create_pr_picker = None;
                                }
                                cx.notify();
                            }
                        }))
                        .child(disp.clone()),
                );
            }
        }
        col = col.child(
            div()
                .relative()
                .w_full()
                .rounded(px(4.0))
                .bg(menu_bg)
                .border_1()
                .border_color(border)
                .overflow_hidden()
                .child(inner)
                .vertical_scrollbar(scroll),
        );
    }

    col.into_any_element()
}
