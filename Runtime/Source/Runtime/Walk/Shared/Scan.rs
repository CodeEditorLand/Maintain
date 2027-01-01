//! # Runtime::Walk::Shared::Scan: scan directories from the local deque until no work is left

impl<F, V> super::WalkShared<'_, F, V>
where
	F: Fn(&Entry::WalkEntryRow) -> bool + Sync,

	V: Fn(&Entry::WalkEntryRow) -> bool + Sync,

{

	/// Scans directories from the local deque until no work is left anywhere.
	pub(in crate::Walk) fn Scan(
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

			let _Working = Working::WalkWorking(self.Pending);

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

				let Entry = Entry::WalkEntryRow::Fn(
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
}

use std::{path::PathBuf, sync::atomic::Ordering};

use crossbeam_deque::Worker;

use super::super::{Entry, Working};
