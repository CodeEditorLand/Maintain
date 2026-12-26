//! # Knowledge::Placement::Apply: apply the active placement rows

/// Apply the active placement rows; returns `(placed, touched)`.
pub(in crate::Knowledge::Cycle::Placement) fn Fn(
	Rows:&[Store::Workflow::Placement::Type],
) -> Result<(usize, Vec<String>), String> {

	let mut Placed = 0usize;

	let mut Touched:Vec<String> = Vec::new();

	for Each in Rows {
		if !super::Active::Fn(&Each.Regime) {
			continue;
		}

		let From = Path::new(&Each.From);

		let To = Path::new(&Each.To);

		if !From.is_file() {
			return Err(format!(
				"placement `{}`: source {} does not exist",

				Each.ID,

				From.display()
			));
		}

		if let Some(Parent) = To.parent() {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!(
					"placement `{}`: cannot create {}: {Cause}",

					Each.ID,

					Parent.display()
				)
			})?;
		}

		std::fs::copy(From, To).map_err(|Cause| {
			format!(
				"placement `{}`: cannot copy {} -> {}: {Cause}",

				Each.ID,

				From.display(),

				To.display()
			)
		})?;

		Placed += 1;

		Touched.push(format!("{}|{}|{}", Each.ID, Each.From, Each.To));
	}

	Ok((Placed, Touched))
}

use std::path::Path;
