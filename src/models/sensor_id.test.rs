// Child module: `super::*` brings in SensorId, and it can see the private field `.0`.
use super::*;

// ---- SensorId::new ----

#[test]
fn new_accepts_letters_digits_dash_and_underscore() {
    let id = SensorId::new("Kitchen-1_a").expect("should be valid");
    assert_eq!(id.0, "Kitchen-1_a");
}

#[test]
fn new_rejects_empty() {
    let err = SensorId::new("").unwrap_err();
    assert!(err.contains("empty"), "unexpected error: {err}");
}

#[test]
fn new_accepts_exactly_max_len() {
    let id = "a".repeat(SensorId::MAX_LEN);
    assert!(SensorId::new(&id).is_ok());
}

#[test]
fn new_rejects_longer_than_max_len() {
    let id = "a".repeat(SensorId::MAX_LEN + 1);
    let err = SensorId::new(&id).unwrap_err();
    assert!(err.contains("exceeds maxlen"), "unexpected error: {err}");
}

#[test]
fn new_rejects_invalid_characters() {
    for id in ["has space", "slash/es", "dot.ted", "café", "emoji🙂"] {
        // the message after the condition is printed when the assert fails
        assert!(SensorId::new(id).is_err(), "'{id}' should be rejected");
    }
}

// ---- JSON (serde) ----
// r#"..."# is a raw string: no escaping needed for the quotes inside.

#[test]
fn deserializes_from_plain_json_string() {
    let id: SensorId = serde_json::from_str(r#""kitchen-1""#).unwrap();
    assert_eq!(id, SensorId::new("kitchen-1").unwrap());
}

#[test]
fn deserialize_rejects_invalid_id() {
    // goes through #[serde(try_from = "String")] → TryFrom → SensorId::new
    let err = serde_json::from_str::<SensorId>(r#""bad id""#).unwrap_err();
    assert!(
        err.to_string().contains("invalid characters"),
        "unexpected error: {err}"
    );
}

#[test]
fn deserialize_rejects_empty_string() {
    assert!(serde_json::from_str::<SensorId>(r#""""#).is_err());
}

#[test]
fn deserialize_rejects_non_string() {
    assert!(serde_json::from_str::<SensorId>("42").is_err());
}

#[test]
fn serializes_to_plain_json_string() {
    let id = SensorId::new("kitchen-1").unwrap();
    assert_eq!(serde_json::to_string(&id).unwrap(), r#""kitchen-1""#);
}
