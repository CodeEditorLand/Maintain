//! # Console::Dispatch::Reduce::Gate: run the store checks as a landing gate: gate [check-id]
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `gate` Console
//!   command: run the store checks as a landing gate: gate [check-id].
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Run the store checks as a landing gate: gate [check-id].
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	let Diagnostics:Vec<_> = Store::Build::Check::Run::Fn(&Path)?
		.into_iter()
		.filter(|Each| {
			match Filter {
				Some(ID) => Each.Check == ID,

				None => true,
			}
		})
		.collect();

	if Diagnostics.is_empty() {
		println!("gate: ok: checks passed");
	} else {
		for Each in &Diagnostics {
			println!(
				"gate: {}[{}]: {} at {}",

				Each.Severity.to_lowercase(),

				Each.Check,

				Each.Message,

				Each.Subject
			);
		}

		println!("gate: {} diagnostic(s)", Diagnostics.len());
	}

	Ok(())
}

use std::path::Path;
