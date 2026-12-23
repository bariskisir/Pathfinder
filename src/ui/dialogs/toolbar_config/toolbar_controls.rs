use super::*;

pub(super) fn btn_toggle(
    id: &'static str,
    icon: AnyIcon,
    label: String,
    checked: bool,
    group_mut: fn(&mut ToolbarGroupsVisibility) -> &mut bool,
    btn_mut: fn(&mut ToolbarButtonsVisibility) -> &mut bool,
) -> ButtonToggleSpec {
    ButtonToggleSpec {
        id,
        icon,
        label,
        checked,
        on_toggle: Box::new(move |a, cx| {
            let slot = btn_mut(&mut a.settings.toolbar_buttons);
            *slot = !*slot;
            if *slot {
                *group_mut(&mut a.settings.toolbar_groups) = true;
            }
            a.persist_settings();
            cx.notify();
        }),
    }
}

pub(super) fn group_toggle(group_mut: fn(&mut ToolbarGroupsVisibility) -> &mut bool) -> ToggleFn {
    Box::new(move |a, cx| {
        let slot = group_mut(&mut a.settings.toolbar_groups);
        *slot = !*slot;
        a.persist_settings();
        cx.notify();
    })
}
