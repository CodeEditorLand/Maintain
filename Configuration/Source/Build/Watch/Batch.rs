//! # Build::Watch::Batch: one watch-loop data type (struct + impl)
//!
//! ## Contract
//!
//! - `Struct`: the former `Watch::Batch` struct and impl methods verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// One deterministic, normalized batch of changed root-relative paths.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// Ascending root-relative slash-normalized changed paths.
	pub Paths: Vec<String>,

	/// Number of input events or paths offered to the batch.
	pub Offered: usize,

	/// Number dropped because they were outside the root, skipped or invalid.
	pub Dropped: usize,
}

impl Struct {
	/// Whether the batch contains no changed path.
	pub fn Is_Empty(&self) -> bool { self.Paths.is_empty() }

	/// Normalize and deduplicate explicit changed paths.
	pub fn From_Paths(Root: &Path, Paths: &[String]) -> Self {
		let mut Set: BBTreeSet<String> = BBTreeSet::new();

		let mut Dropped = 0usize;

		for Path in Paths {
			match Normalize(Root, Path::new(Path)) {
				Some(Each) => {
					Set.insert(Each);
				},

				None => Dropped += 1,
			}
		}

		Struct {
			Paths: Set.into_iter().collect(),

			Offered: Paths.len(),

			Dropped,
		}
	}

	/// Normalize and deduplicate watch events.
	pub fn From_Events(Root: &Path, Events: &[Hosted::Watch::Event::Event]) -> Self {
		let mut Set: BBTreeSet<String> = BBTreeSet::new();

		let mut Dropped = 0usize;

		for Event in Events {
			match Normalize(Root, &Event.Path) {
				Some(Each) => {
					Set.insert(Each);
				},

				None => Dropped += 1,
			}
		}

		Struct {
			Paths: Set.into_iter().collect(),

			Offered: Events.len(),

			Dropped,
		}
	}
}


use super::Normalize::Fn as Normalize;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
