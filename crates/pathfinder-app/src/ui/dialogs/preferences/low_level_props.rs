//! Maps Pathfinder's `LOW_LEVEL_PROPERTIES` catalog to live typed `AppSettings` fields
//! and persisted `AppSettings::low_level_properties` overrides.

use crate::state::PathFinderApp;
use gpui_kit::Context;
use pathfinder_core::AppSettings;
use pathfinder_core::LOW_LEVEL_PROPERTIES;
use pathfinder_core::LowLevelValueKind;

pub(super) struct PropRow {
    pub key: &'static str,
    pub val: String,
    pub default_val: &'static str,
    pub kind: LowLevelValueKind,
    pub is_modified: bool,
}

fn live_typed_value(s: &AppSettings, key: &str) -> Option<String> {
    match key {
        "ui.showToolbar" => Some(s.show_toolbar.to_string()),
        "ui.scrollbarAlwaysVisible" => Some(s.scrollbar_always_visible.to_string()),
        "ui.fonts.defaultSize" => Some(format!("{:.1}", s.ui_font_size)),
        "ui.dpiFactor" => Some(format!("{:.2}", s.ui_scale_factor())),
        "monospaceFont.name" => Some(s.editor_behavior.font_family.clone()),
        "monospaceFont.size" => Some(format!("{:.1}", s.mono_font_size)),
        "executable.language" => Some(s.language.clone()),
        "changes.wordWrap.lineCountLimit" => Some(s.max_diff_lines.to_string()),
        "compare.ignoreAllWhitespace" => Some(s.ignore_whitespace.to_string()),
        "commit.lineLengthGuide.limit2" => Some(s.commit_subject_limit.to_string()),
        "fileMonitor.enabled" => Some(s.auto_refresh_enabled.to_string()),
        "git.allowForcePush" => Some(s.allow_force_push.to_string()),
        "git.pullAutostash" => Some(s.pull_autostash.to_string()),
        "git.fetchPrune" => Some(s.fetch_prune.to_string()),
        "git.fetchTags" => Some(s.fetch_tags.to_string()),
        "log.files.detectRenames" | "renameDetection.enabled" => Some(s.detect_renames.to_string()),
        "updates.autoCheckOnStartup" => Some(s.updates.auto_check_on_startup.to_string()),
        _ => None,
    }
}

/// Applies a new string value to a low-level property, updating the live typed `AppSettings`
/// field when mapped and otherwise storing or clearing the override in `low_level_properties`.
pub(super) fn apply_low_level_value(
    app: &mut PathFinderApp,
    key: &str,
    default_val: &str,
    new_val: String,
    cx: &mut Context<PathFinderApp>,
) {
    let trimmed = new_val.trim();
    let bool_val = trimmed.eq_ignore_ascii_case("true");
    let mut appearance_changed = false;

    match key {
        "ui.showToolbar" => app.settings.show_toolbar = bool_val,
        "ui.scrollbarAlwaysVisible" => {
            app.settings.scrollbar_always_visible = bool_val;
            appearance_changed = true;
        }
        "ui.fonts.defaultSize" => {
            if let Ok(v) = trimmed.parse::<f32>() {
                app.settings.ui_font_size = v.clamp(9.0, 24.0);
                appearance_changed = true;
            }
        }
        "ui.dpiFactor" => {
            if let Ok(v) = trimmed.parse::<f32>() {
                app.settings.ui_scale_percent = (v * 100.0).round().clamp(75.0, 300.0) as u16;
                appearance_changed = true;
            }
        }
        "monospaceFont.name" => {
            if !trimmed.is_empty() {
                app.settings.editor_behavior.font_family = trimmed.to_string();
                appearance_changed = true;
            }
        }
        "monospaceFont.size" => {
            if let Ok(v) = trimmed.parse::<f32>() {
                app.settings.mono_font_size = v.clamp(9.0, 24.0);
                appearance_changed = true;
            }
        }
        "changes.wordWrap.lineCountLimit" => {
            if let Ok(v) = trimmed.parse::<usize>() {
                app.settings.max_diff_lines = v.clamp(200, 100_000);
            }
        }
        "compare.ignoreAllWhitespace" => app.settings.ignore_whitespace = bool_val,
        "commit.lineLengthGuide.limit2" => {
            if let Ok(v) = trimmed.parse::<usize>() {
                app.settings.commit_subject_limit = v.clamp(40, 200);
            }
        }
        "fileMonitor.enabled" => app.settings.auto_refresh_enabled = bool_val,
        "git.allowForcePush" => app.settings.allow_force_push = bool_val,
        "git.pullAutostash" => app.settings.pull_autostash = bool_val,
        "git.fetchPrune" => app.settings.fetch_prune = bool_val,
        "git.fetchTags" => app.settings.fetch_tags = bool_val,
        "log.files.detectRenames" | "renameDetection.enabled" => {
            app.settings.detect_renames = bool_val;
        }
        "updates.autoCheckOnStartup" => app.settings.updates.auto_check_on_startup = bool_val,
        _ => {
            if trimmed == default_val {
                app.settings.low_level_properties.remove(key);
            } else {
                app.settings
                    .low_level_properties
                    .insert(key.to_string(), trimmed.to_string());
            }
        }
    }

    if appearance_changed {
        app.apply_appearance_prefs(cx);
    } else {
        app.persist_settings();
        cx.notify();
    }
}

pub(super) fn build_low_level_props(s: &AppSettings) -> Vec<PropRow> {
    LOW_LEVEL_PROPERTIES
        .iter()
        .map(|spec| {
            let val = live_typed_value(s, spec.key)
                .or_else(|| s.low_level_properties.get(spec.key).cloned())
                .unwrap_or_else(|| spec.default_value.to_string());
            let is_modified = val != spec.default_value;
            PropRow {
                key: spec.key,
                val,
                default_val: spec.default_value,
                kind: spec.kind,
                is_modified,
            }
        })
        .collect()
}
