//! # Console::Dispatch::Action::Claim: mark a mined motif claimed: claim <motif>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `claim`
//!   Console command: mark a mined motif claimed: claim <motif>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Mark a mined motif claimed: claim <motif>.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: claim <motif>");

		return Ok(());
	}

	match Store::Knowledge::Mined::Claim(&Path, Words[1]) {
		Ok(One) => {
			println!("mined {} claimed={}", One.Motif, One.Claimed)
		},

		Err(Why) => println!("{Why}"),
	}

	Ok(())
}

use std::path::Path;
