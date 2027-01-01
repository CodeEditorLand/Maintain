//! # Build::Driver::Export::Store::Refresh_Store: Refresh the derived tables through `Refresh_Derived` and run the store

/// Refresh the derived tables through `Refresh_Derived` and run the store
/// checks; `Ok(())` on no diagnostic, else the refusal naming the count and
/// the first diagnostic's check and subject.
///
/// # Errors
///
/// Returns the refresh failure, a check failure, or a message naming the
/// diagnostic count, check and subject when the store is not clean.
pub(crate) fn Fn(Knowledge:&std::path::Path) -> Result<(), String> {

	Refresh_Derived(Knowledge)?;

	let Diagnostics = match !Absent(Knowledge) {
		true => Store::Build::Check::Run::Fn(Knowledge)?,

		false => Vec::new(),
	};

	match Diagnostics.first() {
		Some(First) => {
			return Err(format!(
				"{} diagnostic(s) on the store: {} at {}",

				Diagnostics.len(),

				First.Check,

				First.Subject
			));
		},

		None => {},
	}

	Ok(())
}

use crate::Build::Driver::{
	Export::{
		Hook::{
			Build::Fn as Build,
		},
		Pipeline::{
			Run::Fn as Run,
		},
		Store::{
			Absent::Fn as Absent,
			Refresh_Derived::Fn as Refresh_Derived,
		},
	},
};

use self::Fn as Refresh_Store;
