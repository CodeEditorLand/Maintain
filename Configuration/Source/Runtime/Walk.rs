//! # Runtime::Walk: the work-stealing directory walk
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Fence>, <Visit>) -> Found::Struct`: walks `Root` in parallel,
//!   asks `Fence` whether a directory may be entered, and asks `Visit` whether
//!   a reached entry belongs in the answer.
//! - `MUST` ask `Fence` only for a directory, and `MUST NOT` open a directory
//!   `Fence` refused.
//! - `MUST` ask `Visit` for every entry the walk reached, and return the kept
//!   paths sorted and de-duplicated.
//! - `MUST NOT` follow a symbolic link: the entry is built from
//!   `DirEntry::file_type`, which reports the link, not its target.
//! - `MUST` count every entry the walk reached in `Scanned`, including the ones
//!   `Visit` refused.
//!
//! ## Limits
//!
//! - Does not report a directory or entry the read fails on: that entry is
//!   skipped and the walk continues.
//! - Does not guarantee a record of the tree for an unwind: a panicking visitor
//!   resumes in the caller.
//!
//! Implementation detail: `Shared`, `Working` and `Next` are used by `Fn`
//! alone. The two callbacks and the answer are the public surface.

pub mod Entry;

pub mod Found;

pub mod Skip;

use std::{
	path::PathBuf,
	sync::atomic::{AtomicUsize, Ordering},
	time::Instant,
};

use crossbeam_deque::{Injector, Steal, Stealer, Worker};

use crate::Runtime::Pool;

/// Crawl `Root`, asking `Fence` which directory may be entered and `Visit`
/// which entry belongs in the answer.
///
/// The answer is sorted and de-duplicated. `Fence` is consulted only for a
/// directory, and `Visit` for every entry that was reached.
///
/// # Panics
///
/// Resumes a worker thread's panic in the caller.
pub fn Fn<F, V>(Root:&std::path::Path, Fence:F, Visit:V) -> Found::Struct
where
	F: Fn(&Entry::Struct) -> bool + Sync,

	V: Fn(&Entry::Struct) -> bool + Sync, {

	let Started = Instant::now();

	let Injector:Injector<(PathBuf, PathBuf)> = Injector::new();

	Injector.push((Root.to_path_buf(), PathBuf::new()));

	let Pending = AtomicUsize::new(1);

	let Scanned = AtomicUsize::new(0);

	let Count = Pool::Workers().max(1);

	let mut Deques:Vec<Worker<(PathBuf, PathBuf)>> = Vec::with_capacity(Count);

	let mut Stealers:Vec<Stealer<(PathBuf, PathBuf)>> =
		Vec::with_capacity(Count);

	for _ in 0..Count {
		let Local = Worker::new_fifo();

		Stealers.push(Local.stealer());

		Deques.push(Local);
	}

	let Shared = Shared {
		Fence:&Fence,

		Injector:&Injector,

		Pending:&Pending,

		Scanned:&Scanned,

		Stealers:&Stealers,

		Visit:&Visit,
	};

	let Collected:Vec<Vec<PathBuf>> = std::thread::scope(|Scope| {
		let mut Handles = Vec::with_capacity(Count);

		for (Identifier, Local) in Deques.into_iter().enumerate() {
			let View = &Shared;

			Handles.push(Scope.spawn(move || View.Scan(Identifier, Local)));
		}

		let mut Out:Vec<Vec<PathBuf>> = Vec::with_capacity(Count);

		for Handle in Handles {
			match Handle.join() {
				Ok(Paths) => Out.push(Paths),

				Err(Cause) => std::panic::resume_unwind(Cause),
			}
		}

		Out
	});

	let mut Paths:Vec<PathBuf> = Vec::new();

	for Each in Collected {
		Paths.extend(Each);
	}

	Paths.sort();

	Paths.dedup();

	Found::Struct {
		Elapsed:Started.elapsed(),

		Paths,

		Scanned:Scanned.load(Ordering::Relaxed),
	}
}

/// Releases one directory's slot in `Pending`, even on an unwind.
struct Working<'A>(&'A AtomicUsize);

impl Drop for Working<'_> {

	fn drop(&mut self) { self.0.fetch_sub(1, Ordering::SeqCst); }
}

/// The shared state of one walk, borrowed by every worker thread.
#[derive(Clone, Copy)]
struct Shared<'A, F, V> {

	Injector:&'A Injector<(PathBuf, PathBuf)>,

	Stealers:&'A [Stealer<(PathBuf, PathBuf)>],

	Pending:&'A AtomicUsize,

	Scanned:&'A AtomicUsize,

	Fence:&'A F,

	Visit:&'A V,
}

impl<F, V> Shared<'_, F, V>
where
	F: Fn(&Entry::Struct) -> bool + Sync,

	V: Fn(&Entry::Struct) -> bool + Sync,

{

	/// Scans directories from the local deque until no work is left anywhere.
	fn Scan(
		&self,

		Identifier:usize,

		Local:Worker<(PathBuf, PathBuf)>,
	) -> Vec<PathBuf> {
		let mut Paths:Vec<PathBuf> = Vec::new();

		let mut Cursor = Identifier;

		loop {
			let (Directory, Relative) = match Self::Next(
				&Local,

				self.Injector,

				self.Stealers,

				&mut Cursor,
			) {
				Some(Work) => Work,

				None => {
					match self.Pending.load(Ordering::SeqCst) {
						0 => break,

						_ => {
							std::thread::yield_now();

							continue;
						},
					}
				},
			};

			let _Working = Working(self.Pending);

			let Entries = M!(Take_Ok_Or(
				std::fs::read_dir(&Directory),

				Entries,

				_,

				continue
			));

			for Each in Entries.flatten() {
				let Name = Each.file_name();

				let Path = Each.path();

				let FileType =
					M!(Take_Ok_Or(Each.file_type(), FileType, _, continue));

				let IsDirectory = FileType.is_dir();

				let Below = Relative.join(&Name);

				let Entry = Entry::Struct::Fn(
					&Path,

					&Below,

					&Name,

					IsDirectory,

					FileType.is_file(),
				);

				if (self.Visit)(&Entry) {
					Paths.push(Path.clone());
				}

				// A refused directory is never descended into, so its whole
				// subtree is never opened.
				if IsDirectory && (self.Fence)(&Entry) {
					// Count the child as pending *before* it becomes visible
					// in a deque: otherwise another worker can observe every
					// deque empty and a zero pending count while work is still
					// on its way in.
					self.Pending.fetch_add(1, Ordering::SeqCst);

					Local.push((Path, Below));
				}

				self.Scanned.fetch_add(1, Ordering::Relaxed);
			}
		}

		Paths
	}

	/// Takes one unit of work: the local deque first, then the injector, then
	/// a peer's deque, round-robin from the caller's own slot.
	fn Next(
		Local:&Worker<(PathBuf, PathBuf)>,

		Injector:&Injector<(PathBuf, PathBuf)>,

		Stealers:&[Stealer<(PathBuf, PathBuf)>],

		Cursor:&mut usize,
	) -> Option<(PathBuf, PathBuf)> {
		match Local.pop() {
			Some(Work) => return Some(Work),

			None => {},
		}

		loop {
			match Injector.steal_batch_and_pop(Local) {
				Steal::Success(Work) => return Some(Work),

				Steal::Retry => continue,

				Steal::Empty => break,
			}
		}

		let Count = Stealers.len();

		for Step in 0..Count {
			let Index = (*Cursor + Step) % Count;

			loop {
				match Stealers[Index].steal_batch_and_pop(Local) {
					Steal::Success(Work) => {
						*Cursor = (Index + 1) % Count;

						return Some(Work);
					},

					Steal::Retry => continue,

					Steal::Empty => break,
				}
			}
		}

		None
	}
}
