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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use crate::AppState;

    #[test]
    fn an_account_read_stops_the_one_before_and_cancel_stops_a_read_of_labels() {
        let state = AppState::new(PathBuf::new());
        let first = state.account_stop().start();
        let second = state.account_stop().start();
        assert!(first.load(Ordering::Relaxed));
        assert!(!second.load(Ordering::Relaxed));

        state.request_cancel();
        let reading = Arc::new(AtomicBool::new(false));
        state.set_cancel(reading.clone());
        state.request_cancel();
        assert!(reading.load(Ordering::Relaxed));
    }
}
