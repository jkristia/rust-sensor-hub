use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Reading {
    sensor: String,
    value: f64,
}

impl Reading {
    pub fn new(sensor: &str, value: f64) -> Self {
        let reading: Reading = Reading {
            sensor: sensor.to_string(),
            value,
        };
        reading // instead of return reading;
    }
}
