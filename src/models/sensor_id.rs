use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
//  tuple struct which contains a single inner field of type String
pub struct SensorId(String);

impl SensorId {
    pub fn new(sensor_id: &str) -> Result<SensorId, String> {
        let id = sensor_id.to_string();
        // validate id
        Ok(SensorId(id))
    }
}
