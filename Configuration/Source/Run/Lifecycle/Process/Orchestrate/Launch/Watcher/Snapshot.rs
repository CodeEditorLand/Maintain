//! # Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Snapshot: the observed files of every watched path
//!
//! ## Contract
//!
//! - `Fn(Paths) -> Map`: returns the stamp of every regular file under each
//!   watched path, keyed by the path's display string.
//! - `MUST` accept both a directory and a single file as a watched path.
//! - `MUST` skip every directory of the shared `Runtime::Walk::Skip` fence
//!   through the generated `Watcher::Skip` projection.
//! - Refuses nothing: an unreadable path or entry is left out rather than
//!   aborting the watch loop.
//!
//! ## Limits
//!
//! - Does not follow symbolic links; a link is neither a directory nor a
//!   regular file for this walk.

/// The observed files of every watched path, keyed by display path.
pub type Map = bbtree::unsync::BBTreeMap<String, Stamp>;

/// Snapshot every regular file under the watched paths.
pub fn Fn(Paths:&[String]) -> Map {

	let mut Out:Map = Map::new();

	for Each in Paths {
		Walk(std::path::Path::new(Each), &mut Out);
	}

	Out
}

/// Add one path and, when it is a directory, its descendants to the snapshot.
fn Walk(Path:&std::path::Path, Out:&mut Map) {

	let Meta = match std::fs::metadata(Path) {
		Ok(It) => It,

		Err(_) => return,
	};

	match Meta.is_file() {
		true => {
			Out.insert(
				Path.display().to_string(),

				Stamp { Len:Meta.len(), Modified:Meta.modified().ok() },
			);

			return;
		},

		false => {},
	}

	match Meta.is_dir() {
		true => {},

		false => return,
	}

	let Entries = match std::fs::read_dir(Path) {
		Ok(It) => It,

		Err(_) => return,
	};

	for Entry in Entries.flatten() {
		let Kind = match Entry.file_type() {
			Ok(It) => It,

			Err(_) => continue,
		};

		let Child = Entry.path();

		match Kind.is_dir() {
			true => {
				match Skip::Fn(&Entry.file_name().to_string_lossy()) {
					true => continue,

					false => Walk(&Child, Out),
				}
			},

			false => {
				match Kind.is_file() {
					true => {},

					false => continue,
				}

				let Meta = match Entry.metadata() {
					Ok(It) => It,

					Err(_) => continue,
				};

				Out.insert(
					Child.display().to_string(),

					Stamp { Len:Meta.len(), Modified:Meta.modified().ok() },
				);
			},
		}
	}
}

use super::{Skip, Stamp::Struct as Stamp};
