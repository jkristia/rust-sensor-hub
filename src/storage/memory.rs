use std::{collections::HashMap, sync::Mutex};

use crate::{models::Reading, storage::ReadingStore};

#[derive(Debug, Default)]
pub struct MemoryStore {
    // fields by default are prive and can only be accessed within this same file
    // Mutex - locked access
    readings: Mutex<HashMap<String, Reading>>,
}

impl ReadingStore for MemoryStore {
    fn count(&self) -> i64 {
        // example of scoped lock
        let count = {
            // create a block for scoped locking
            // locked while guard is in scope
            let result = self.readings.lock();
            let guard = result.unwrap();
            i64::try_from(guard.len()).unwrap()
        }; // lock released
        count // return 
    }
}
