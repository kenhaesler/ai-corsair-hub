//! Hands the hubs back to their firmware before the process ends.
//!
//! Quit, restart and the updater all end in Tauri's `cleanup_before_exit`,
//! which drops every resource in the app's resource table. Keeping the guard
//! in that table gives one place that covers all of them. The updater calls
//! `std::process::exit` right afterwards, so the guard has to wait: a hub left
//! in software mode mid-transfer can stop animating its LEDs until it is
//! cycled through hardware mode.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use tracing::{info, warn};

use crate::state::HwCommand;

/// Upper bound for the wait. `shutdown_hardware` allows 5 s per hub; a stuck
/// hub must not keep the app from closing.
const RELEASE_TIMEOUT: Duration = Duration::from_secs(12);

pub struct HardwareGuard {
    tx: mpsc::Sender<HwCommand>,
    /// Disconnects when the hardware thread has ended. Taken on release.
    done: Mutex<Option<mpsc::Receiver<()>>>,
    released: Arc<AtomicBool>,
    timeout: Duration,
}

impl HardwareGuard {
    pub fn new(tx: mpsc::Sender<HwCommand>, done: mpsc::Receiver<()>) -> Self {
        Self {
            tx,
            done: Mutex::new(Some(done)),
            released: Arc::new(AtomicBool::new(false)),
            timeout: RELEASE_TIMEOUT,
        }
    }

    /// Set once the hubs have been given up; outlives the guard.
    pub fn released_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.released)
    }

    /// Stop the hardware thread and wait for it to finish. Runs once.
    fn release(&self) {
        let Some(done) = self.done.lock().ok().and_then(|mut d| d.take()) else {
            return;
        };
        self.released.store(true, Ordering::SeqCst);
        // Fails only if the thread is already gone; the wait then returns at once.
        let _ = self.tx.send(HwCommand::Shutdown);
        match done.recv_timeout(self.timeout) {
            Err(mpsc::RecvTimeoutError::Timeout) => {
                warn!("Hardware thread did not stop in time — exiting anyway");
            }
            _ => info!("Hardware released before exit"),
        }
    }
}

impl Drop for HardwareGuard {
    fn drop(&mut self) {
        self.release();
    }
}

impl tauri::Resource for HardwareGuard {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn drop_waits_until_the_hardware_thread_has_finished() {
        let (tx, rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel::<()>();
        let finished = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&finished);
        std::thread::spawn(move || {
            let _done = done_tx;
            assert!(matches!(rx.recv(), Ok(HwCommand::Shutdown)));
            std::thread::sleep(Duration::from_millis(100));
            flag.store(true, Ordering::SeqCst);
        });

        let guard = HardwareGuard::new(tx, done_rx);
        let released = guard.released_flag();
        assert!(!released.load(Ordering::SeqCst));
        drop(guard);

        assert!(finished.load(Ordering::SeqCst), "returned before the hubs were released");
        assert!(released.load(Ordering::SeqCst));
    }

    #[test]
    fn a_stuck_hardware_thread_does_not_block_exit() {
        let (tx, _rx) = mpsc::channel();
        let (_done_tx, done_rx) = mpsc::channel::<()>();
        let mut guard = HardwareGuard::new(tx, done_rx);
        guard.timeout = Duration::from_millis(50);
        let start = Instant::now();
        drop(guard);
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn a_dead_hardware_thread_releases_at_once() {
        let (tx, rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel::<()>();
        drop((rx, done_tx));
        let start = Instant::now();
        drop(HardwareGuard::new(tx, done_rx));
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
