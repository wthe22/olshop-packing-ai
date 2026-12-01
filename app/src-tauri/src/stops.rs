//! A stop flag for work a newer run of its kind replaces, or **Cancel** stops.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(crate) struct Stops(Mutex<Arc<AtomicBool>>);

impl Stops {
    /// A new run's flag; the run before it stops.
    pub(crate) fn start(&self) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        let before = std::mem::replace(&mut *self.0.lock().unwrap(), flag.clone());
        before.store(true, Ordering::Relaxed);
        flag
    }

    /// Stop the running one.
    pub(crate) fn stop(&self) {
        self.0.lock().unwrap().store(true, Ordering::Relaxed);
    }
}
