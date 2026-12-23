use crate::foundation::LOW_LEVEL_PROPERTIES;
use crate::foundation::LowLevelValueKind;

#[test]
fn catalog_defaults_match_their_declared_value_kinds() {
    for spec in LOW_LEVEL_PROPERTIES {
        match spec.kind {
            LowLevelValueKind::Bool => assert!(
                matches!(spec.default_value, "true" | "false"),
                "`{}` must default to a boolean literal",
                spec.key
            ),
            LowLevelValueKind::Int => assert!(
                spec.default_value.parse::<i64>().is_ok(),
                "`{}` must default to an integer literal",
                spec.key
            ),
            LowLevelValueKind::Float => assert!(
                spec.default_value.parse::<f64>().is_ok(),
                "`{}` must default to a float literal",
                spec.key
            ),
            LowLevelValueKind::String => {}
        }
    }
}
