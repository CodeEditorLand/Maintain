//! # Console::Dispatch::Journal::Watch: new store rows since the last watch
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `watch`
//!   Console command: new store rows since the last watch.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// New store rows since the last watch.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = Store::Knowledge::Change::Read(&Path)?;

	if Rows.len() <= *Watched {
		println!("watch: no new changes ({} total)", Rows.len());
	} else {
		for Each in &Rows[*Watched..] {
			println!(
				"  {}  {}  {}  {}",
				Each.At, Each.Path, Each.Predicate, Each.Verdict
			);
		}

		println!("watch: {} new change(s)", Rows.len() - *Watched);
	}

	*Watched = Rows.len();

	Ok(())
}

use std::path::Path;
