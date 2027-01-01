//! # Knowledge::Workaround::Fn: write the declared workaround rows and their obligation causes

/// Write the declared workaround rows and their obligation causes into the
/// store and report how many of each were written.
///
/// # Errors
///
/// Returns an error string when writing the obligations or the workaround
/// rows fails.
pub fn Fn(Store:&Path) -> Result<(usize, usize), String> {

	let Rows = super::Rows::Fn();

	let Causes = super::Obligations::Fn();

	let Obligation_Count = Store::Workflow::Obligation::Write(Store, &Causes)?;

	Ok((
		Store::Workflow::Workaround::Write_With::Fn(
			Store,

			&Rows,

			Rows.len(),

			0,

			"maintain:workaround",

			"workarounds",
		)?,

		Obligation_Count,
	))
}

use std::path::Path;
