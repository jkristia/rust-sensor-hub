use crate::models::SensorId;
use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")] // JSON in camelCase, internally snake_Case
pub struct Reading {
    sensor_id: SensorId,
    unit_location: Option<String>,
    value: f64,
}

impl Reading {
    pub fn new(sensor: &SensorId, value: f64) -> Self {
        let reading: Reading = Reading {
            sensor_id: sensor.clone(),
            unit_location: None,
            value,
        };
        reading // instead of return reading;
    }
    pub fn sensor_id(&self) -> &SensorId {
        // return a borrowed field (a pointer, not a copy)
        &self.sensor_id
    }
}
