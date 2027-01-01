//! # Console::Dispatch::Key::Query: query graph views: digests, memo
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `query`
//!   Console command: query graph views: digests, memo.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Query graph views: digests, memo.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	match Words.get(1).copied() {
		Some("digests") => {
			let Snapshot = match Path.is_file() {
				true => Some(Store::Foundation::Family::Snapshot::Fn(Path)?),

				false => None,
			};

			for One in Store::Foundation::Family::All::Fn() {
				let Name = One.Name();

				let Rows = match &Snapshot {
					Some(Snapshot) => Snapshot.Count(&Name)?,

					None => 0,
				};

				if Rows == 0 {
					continue;
				}

				let Digest = match &Snapshot {
					Some(Snapshot) => Snapshot.Digest(&Name)?,

					None => String::new(),
				};

				println!("{Name} rows={Rows} digest={Digest}");
			}
		},

		_ => println!("usage: query digests"),
	}

	Ok(())
}

use std::path::Path;
