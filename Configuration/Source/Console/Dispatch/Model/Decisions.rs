//! # Console::Dispatch::Model::Decisions: decision records (id, kind, subject, gate, why), optional filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `decisions`
//!   Console command: decision records (id, kind, subject, gate, why), optional
//!   filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Decision records (id, kind, subject, gate, why), optional filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	for Each in Store::Workflow::Decision::Read(&Path)? {
		match &Filter {
			Some(Filter) => {
				if !Each.Subject.contains(&Filter[..])

					&& !Each.ID.contains(&Filter[..])

				{
					continue;
				}
			},

			None => {},
		}

		println!(
			"{} kind={} subject={} gate={} why={}",

			Each.ID, Each.Kind, Each.Subject, Each.Gate, Each.Why
		);
	}

	Ok(())
}

use std::path::Path;
