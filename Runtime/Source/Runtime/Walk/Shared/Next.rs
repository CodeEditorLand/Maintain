//! # Runtime::Walk::Shared::Next: take one unit of work from the deques

impl<F, V> super::WalkShared<'_, F, V>
where
	F: Fn(&Entry::WalkEntryRow) -> bool + Sync,
	V: Fn(&Entry::WalkEntryRow) -> bool + Sync,
{
	/// Takes one unit of work: the local deque first, then the injector, then
	/// a peer's deque, round-robin from the caller's own slot.
	pub(super) fn Next(
		Local: &Worker<(PathBuf, PathBuf)>,

		Injector: &Injector<(PathBuf, PathBuf)>,

		Stealers: &[Stealer<(PathBuf, PathBuf)>],

		Cursor: &mut usize,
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

use std::path::PathBuf;

use crossbeam_deque::{Injector, Steal, Stealer, Worker};

use super::super::Entry;
