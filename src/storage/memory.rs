use std::{collections::HashMap, sync::Mutex};

use crate::{
    models::{Reading, SensorId},
    storage::ReadingStore,
};

#[derive(Debug, Default)]
pub struct MemoryStore {
    // fields by default are prive and can only be accessed within this same file
    // Mutex - locked access
    readings: Mutex<HashMap<SensorId, Reading>>,
}

impl ReadingStore for MemoryStore {
    fn insert(&self, sensor: Reading) {
        let id = sensor.sensor_id().clone();
        let result = self.readings.lock();
        let mut map = result.unwrap();
        map.insert(id, sensor);
    }
    fn all(&self) -> Vec<Reading> {
        let result = self.readings.lock();
        let map = result.unwrap();
        //
        map.values().cloned().collect()
    }
    fn get(&self, id: &SensorId) -> Option<Reading> {
        let result = self.readings.lock();
        let map = result.unwrap();
        let reading = map.get(id);
        reading.cloned()
    }
}
