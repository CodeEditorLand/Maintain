//! # Code::Entry::Eval_One: evaluate one command/form segment
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Trimmed:&str, Watched:&mut usize) -> Result<(), String>`:
//!   classify one segment through `Console::Commands::Classify` and run its
//!   form; every other form is a Console command dispatched through
//!   `Console::Route::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `Code::Entry`; the parent module owns the shared contract.

/// Evaluate one command/form segment.
pub(crate) fn Fn(
	Store: &Path,

	Trimmed: &str,

	Watched: &mut usize,
) -> Result<(), String> {
	if Trimmed.is_empty() {
		return Ok(());
	}

	let (Form, Rest) =
		match Trimmed.find(|Ch: char| Ch.is_whitespace() || Ch == '(') {
			Some(At) => (&Trimmed[..At], Trimmed[At..].trim()),

			None => (Trimmed, ""),
		};

	if Form == "?" {
		super::Help::Fn();

		return Ok(());
	}

	match crate::Console::Commands::Classify(Form) {
		Some(crate::Console::Commands::Form::Help) => super::Help::Fn(),

		Some(crate::Console::Commands::Form::Abilities) => {
			super::Abilities::Fn()
		},

		Some(crate::Console::Commands::Form::Type) => {
			crate::Code::Lookup::Type::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::Member) => {
			crate::Code::Lookup::Member::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::Hole) => {
			crate::Code::Lookup::Hole::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::Schema) => {
			crate::Code::Lookup::Schema::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::Meaning) => {
			crate::Code::Lookup::Meaning::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::Feature) => {
			crate::Code::Form::Feature::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::When) => {
			crate::Code::Form::When::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::Land) => {
			crate::Code::Form::Land::Fn(Store, Rest)?
		},

		Some(crate::Console::Commands::Form::Walk) => {
			crate::Code::Form::Walk::Fn(Store, Rest)?
		},

		Some(_) => {
			// Every other form is a Console command; dispatch uses the same
			// compile-time generated classification.
			let Words: Vec<&str> = Trimmed.split_whitespace().collect();

			crate::Console::Route::Fn(Store, &Words, Watched)?;
		},

		None => {
			println!("code: unknown form `{Form}`; see `abilities`");
		},
	}

	Ok(())
}

use std::path::Path;
