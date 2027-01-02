//! # Runtime::Walk::Fn::Fn: crawl a root with a fence and a visitor

/// Crawl `Root`, asking `Fence` which directory may be entered and `Visit`
/// which entry belongs in the answer.
///
/// The answer is sorted and de-duplicated. `Fence` is consulted only for a
/// directory, and `Visit` for every entry that was reached.
///
/// # Panics
///
/// Resumes a worker thread's panic in the caller.
pub fn Fn<F, V>(
	Root: &std::path::Path,

	Fence: F,

	Visit: V,
) -> Found::WalkFound
where
	F: Fn(&Entry::WalkEntryRow) -> bool + Sync,
	V: Fn(&Entry::WalkEntryRow) -> bool + Sync, {
	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Started = Clock.Uptime();

	let Injector: Injector<(PathBuf, PathBuf)> = Injector::new();

	Injector.push((Root.to_path_buf(), PathBuf::new()));

	let Pending = AtomicUsize::new(1);

	let Scanned = AtomicUsize::new(0);

	let Count = crate::Pool::Capacity::Workers::Fn().max(1);

	let mut Deques: Vec<Worker<(PathBuf, PathBuf)>> = Vec::with_capacity(Count);

	let mut Stealers: Vec<Stealer<(PathBuf, PathBuf)>> =
		Vec::with_capacity(Count);

	for _ in 0..Count {
		let Local = Worker::new_fifo();

		Stealers.push(Local.stealer());

		Deques.push(Local);
	}

	let Shared = Shared::WalkShared {
		Fence: &Fence,

		Injector: &Injector,

		Pending: &Pending,

		Scanned: &Scanned,

		Stealers: &Stealers,

		Visit: &Visit,
	};

	let Collected: Vec<Vec<PathBuf>> = std::thread::scope(|Scope| {
		let mut Handles = Vec::with_capacity(Count);

		for (Identifier, Local) in Deques.into_iter().enumerate() {
			let View = &Shared;

			Handles.push(Scope.spawn(move || View.Scan(Identifier, Local)));
		}

		let mut Out: Vec<Vec<PathBuf>> = Vec::with_capacity(Count);

		for Handle in Handles {
			match Handle.join() {
				Ok(Paths) => Out.push(Paths),

				Err(Cause) => std::panic::resume_unwind(Cause),
			}
		}

		Out
	});

	let mut Paths: Vec<PathBuf> = Vec::new();

	for Each in Collected {
		Paths.extend(Each);
	}

	Paths.sort();

	Paths.dedup();

	Found::WalkFound {
		Elapsed: Clock.Uptime().saturating_sub(Started),

		Paths,

		Scanned: Scanned.load(Ordering::Relaxed),
	}
}

use std::{
	path::PathBuf,
	sync::atomic::{AtomicUsize, Ordering},
};

use crossbeam_deque::{Injector, Stealer, Worker};

use super::{Entry, Found, Shared};
