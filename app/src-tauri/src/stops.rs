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
    use std::sync::atomic::Ordering;

    use crate::AppState;

    #[test]
    fn a_run_stops_the_one_before_and_each_job_has_a_stop_of_its_own() {
        let state = AppState::new(PathBuf::new());
        let first = state.range_stop().start();
        let second = state.range_stop().start();
        assert!(first.load(Ordering::Relaxed));
        assert!(!second.load(Ordering::Relaxed));

        let (reading, checking) = (state.read_stop().start(), state.check_stop().start());
        state.check_stop().stop();
        assert!(checking.load(Ordering::Relaxed));
        assert!(
            !reading.load(Ordering::Relaxed),
            "Check data's Stop is its own"
        );
        state.clear_draft();
        assert!(reading.load(Ordering::Relaxed));
    }
}
