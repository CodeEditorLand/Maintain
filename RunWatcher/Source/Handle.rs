//! # RunWatcher::Handle: the stop control of one running watcher
//!
//! ## Contract
//!
//! - `RunWatcherHandle`: one watcher thread together with its stop flag.
//! - `Stop(&mut self)`: sets the stop flag and joins the thread.
//! - `Detach(mut self)`: drops the stop control and the join handle, leaving
//!   the thread running until the process exits.
//! - `Drop`: stops and joins a handle that was not detached, so a dropped
//!   handle never leaves a live watcher behind.
//!
//! ## Limits
//!
//! - `Stop` waits for the current period slice (at most 25 ms) to finish; it
//!   never interrupts a running callback.

/// One running watcher thread and its stop flag.
pub struct RunWatcherHandle {

	/// The stop flag the thread polls; `None` once detached.
	Stop: Option<Arc<AtomicBool>>,

	/// The thread join handle; `None` once detached or stopped.
	Thread: Option<JoinHandle<()>>,
}

impl RunWatcherHandle {

	/// Wrap a spawned watcher thread and its stop flag.
	pub fn New(Stop: Arc<AtomicBool>, Thread: JoinHandle<()>) -> Self {
		Self { Stop: Some(Stop), Thread: Some(Thread) }
	}

	/// Ask the watcher to stop and wait for its thread to finish.
	pub fn Stop(&mut self) {
		match self.Stop.take() {
			Some(Flag) => {
				Flag.store(true, Ordering::SeqCst);
			},

			None => return,
		}

		match self.Thread.take() {
			Some(Thread) => {
				let _ = Thread.join();
			},

			None => {},
		}
	}

	/// Leave the watcher running until the process exits.
	pub fn Detach(mut self) {
		self.Stop = None;

		let _ = self.Thread.take();
	}
}

impl Drop for RunWatcherHandle {

	fn drop(&mut self) { self.Stop(); }
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	thread::JoinHandle,
};
