use super::{CtxEntry, citem, citem_ext, truncate_str};
use crate::foundation::settings::SavedFileFilter;
use crate::state::PathFinderApp;

pub(super) fn build_entries(app: &PathFinderApp, current: SavedFileFilter) -> Vec<CtxEntry> {
    let saved = &app.settings.saved_file_filters;
    let already_saved = saved.contains(&current);
    let remember = current.clone();
    let mut entries = vec![
        CtxEntry::Header(app.t("files.saved_filters").to_string()),
        CtxEntry::Separator,
        citem_ext(
            "files-remember-filter",
            app.t("files.remember_filter").to_string(),
            "",
            !current.pattern.trim().is_empty() && !already_saved,
            false,
            Box::new(move |app, _, cx| {
                if !app.settings.saved_file_filters.contains(&remember) {
                    app.settings.saved_file_filters.push(remember.clone());
                    app.persist_settings();
                    cx.notify();
                }
            }),
        ),
        citem_ext(
            "files-forget-filter",
            app.t("files.forget_filter").to_string(),
            "",
            already_saved,
            false,
            Box::new(move |app, _, cx| {
                app.settings.saved_file_filters.retain(|saved| saved != &current);
                app.persist_settings();
                cx.notify();
            }),
        ),
    ];

    if !saved.is_empty() {
        entries.push(CtxEntry::Separator);
    }
    entries.extend(saved.iter().enumerate().map(|(index, saved)| {
        let saved = saved.clone();
        let pattern = truncate_str(&saved.pattern, 48);
        let label = if saved.regex { format!(".*  {pattern}") } else { pattern };
        citem(
            format!("files-saved-filter-{index}"),
            label,
            false,
            Box::new(move |app, window, cx| {
                app.settings.file_filter_regex = saved.regex;
                app.file_filter_input.update(cx, |input, cx| input.set_value(saved.pattern.clone(), window, cx));
                app.persist_settings();
                cx.notify();
            }),
        )
    }));
    entries
}
