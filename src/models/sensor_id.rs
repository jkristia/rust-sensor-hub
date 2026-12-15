use std::fmt;

use serde::{Deserialize, Serialize};

/// tuple struct which contains a single inner field of type String
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(try_from = "String")]
pub struct SensorId(String);

impl SensorId {
    pub const MAX_LEN: usize = 50;
    pub fn new(sensor_id: &str) -> Result<SensorId, String> {
        // validate id
        if sensor_id.is_empty() {
            return Err("id is empty".into());
        }
        if sensor_id.len() > Self::MAX_LEN {
            return Err(format!(
                "id len {} exceeds maxlen {}",
                sensor_id.len(),
                Self::MAX_LEN
            ));
        }
        let valid = sensor_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err("id contains one or more invalid characters".into());
        }
        let id = sensor_id.to_string();
        Ok(SensorId(id))
    }
}

impl TryFrom<String> for SensorId {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        // create a new id, it already returns  OK / Err<string>
        SensorId::new(&value)
    }
}

// add support for to_string() on SensorId
impl fmt::Display for SensorId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// Unit tests are in sensor_id.test.rs, next to this file. They are still a child module of this one.
// #[cfg(test)]: only compiled by `cargo test`, not into the server binary.
// #[path]: load the module from this file instead of the default sensor_id/tests.rs.
#[cfg(test)]
#[path = "sensor_id.test.rs"]
mod tests;
