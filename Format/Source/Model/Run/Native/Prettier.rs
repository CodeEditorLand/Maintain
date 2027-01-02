//! # Format::Model::Run::Native::Prettier: the native rules of the `Prettier` pass
//!
//! ## Contract
//!
//! - `Fn`: run the TypeScript blank-line rule (`Rule::Blank::TypeScript::Fn`)
//!   for one target and, for a script file, merge it with the key sort
//!   (`Rule::Keys::TypeScript::Fn`); a non-script file keeps the blank-line
//!   outcome alone.
//! - `MUST` keep the key-sort outcome first and the blank-line outcome second in
//!   `Run::Merge::Fn` (mechanism: the argument order).
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run::Native`; the parent module owns the
//!   shared contract. The pass declaration (`Kind::Pass::Rows`) names this leaf
//!   as the `Prettier` native rule.

/// Run the Prettier blank-line and script key-sort rules for one target.
///
/// # Errors
///
/// Returns `Err` when either rule fails on the file.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Option<Outcome::FormatOutcomeRow>> {
	let Blanked = crate::Rule::Blank::TypeScript::Fn(Target)?;

	match Style::Keys::Rule::Is_Script::Fn(&Target.Path) {
		true => {
			let Sorted = crate::Rule::Keys::TypeScript::Fn(Target)?;

			Ok(Some(match Blanked {
				Some(Blanked) => {
					crate::Model::Run::Merge::Fn(Sorted, Blanked)
				},

				None => Sorted,
			}))
		},

		false => Ok(Blanked),
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
