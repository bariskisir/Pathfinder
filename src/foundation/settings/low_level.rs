#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LowLevelValueKind {
    Bool,
    Int,
    Float,
    String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LowLevelPropertySpec {
    pub key: &'static str,
    pub kind: LowLevelValueKind,
    pub default_value: &'static str,
}

const fn b(key: &'static str, default_value: &'static str) -> LowLevelPropertySpec {
    LowLevelPropertySpec { key, kind: LowLevelValueKind::Bool, default_value }
}

const fn i(key: &'static str, default_value: &'static str) -> LowLevelPropertySpec {
    LowLevelPropertySpec { key, kind: LowLevelValueKind::Int, default_value }
}

const fn f(key: &'static str, default_value: &'static str) -> LowLevelPropertySpec {
    LowLevelPropertySpec { key, kind: LowLevelValueKind::Float, default_value }
}

const fn s(key: &'static str, default_value: &'static str) -> LowLevelPropertySpec {
    LowLevelPropertySpec { key, kind: LowLevelValueKind::String, default_value }
}

#[path = "general_properties.rs"]
mod general_properties;
#[path = "view_properties.rs"]
mod view_properties;

const GENERAL: &[LowLevelPropertySpec] = general_properties::PROPERTIES;
const VIEWS: &[LowLevelPropertySpec] = view_properties::PROPERTIES;
pub const LOW_LEVEL_PROPERTIES: &[LowLevelPropertySpec] = &{
    let mut result = [GENERAL[0]; GENERAL.len() + VIEWS.len()];
    let mut index = 0;
    while index < result.len() {
        result[index] = if index < GENERAL.len() { GENERAL[index] } else { VIEWS[index - GENERAL.len()] };
        index += 1;
    }
    result
};
