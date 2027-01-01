//! # Runtime::Walk::Shared: the shared state of one walk
//!
//! ## Contract
//!
//! - `WalkShared`: the injector, the stealers, the pending and scanned
//!   counters, and the fence and visitor callbacks, borrowed by every worker
//!   thread.
//! - `Scan::Fn`: scans directories from the local deque until no work is left
//!   anywhere.
//! - `Next::Fn`: takes one unit of work: the local deque first, then the
//!   injector, then a peer's deque round-robin.
//!
//! ## Limits
//!
//! - Does not own the walk's lifetime; the caller keeps the borrowed state
//!   alive for the scoped threads.
//!
//! Schema index: `Shared` declares its struct and its two method leaves.

#[path = "Shared/Next.rs"]
pub mod Next;

#[path = "Shared/Scan.rs"]
pub mod Scan;

/// The shared state of one walk, borrowed by every worker thread.
#[derive(Clone, Copy)]
pub(super) struct WalkShared<'A, F, V> {
	pub(super) Injector: &'A Injector<(PathBuf, PathBuf)>,

	pub(super) Stealers: &'A [Stealer<(PathBuf, PathBuf)>],

	pub(super) Pending: &'A AtomicUsize,

	pub(super) Scanned: &'A AtomicUsize,

	pub(super) Fence: &'A F,

	pub(super) Visit: &'A V,
}

use std::{path::PathBuf, sync::atomic::AtomicUsize};

use crossbeam_deque::{Injector, Stealer};
