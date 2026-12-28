//! # Knowledge::Placement::Fn: apply every active placement in the store

/// Apply every active placement in the store, seeding the defaults when the
/// table is empty. Returns how many were placed.
///
/// # Errors
///
/// Returns a message when the store transaction fails (other than a lock held
/// by another process), a source is missing, or a parent directory or copy
/// cannot be created or written.
pub fn Fn(Store:&Path) -> Result<usize, String> {

	// R17: with `Knowledge.redb` absent the declared placements are applied
	// from the compiled-in defaults without opening or creating the store.
	if crate::Build::Driver::Export::Store::Absent::Fn(Store) {
		let Rows = Store::Workflow::Placement::Defaults();

		let (Placed, _Touched) = super::Apply::Fn(&Rows)?;

		println!(
			"note: placement store absent ({}); {} placement(s) applied from \
			 defaults",
			Store.display(),

			Placed
		);

		return Ok(Placed);
	}

	match Store::Foundation::Family::Txn::Fn(Store, || {
		let mut Rows = Store::Workflow::Placement::Read(Store)?;

		if Rows.is_empty() {
			Rows = Store::Workflow::Placement::Defaults();

			Store::Workflow::Placement::Write(Store, &Rows)?;
		}

		let (Placed, Touched) = super::Apply::Fn(&Rows)?;

		Store::Flow::Reduction::Append::Fn(
			Store,

			"Placement::Apply",

			&Projective::File::Digest_Of::Fn(&Touched.join(";")),

			&Touched,
		)?;

		Ok(Placed)
	}) {
		Ok(Count) => Ok(Count),

		Err(Cause) if super::Locked::Fn(&Cause) => super::Fallback::Fn(Store),

		Err(Cause) => Err(Cause),
	}
}

use std::path::Path;
