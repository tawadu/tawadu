//! Small serde helpers shared across the app.

/// Decode a serde snake_case key back into a config value.
pub(crate) fn decode<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(key.to_string())).ok()
}
