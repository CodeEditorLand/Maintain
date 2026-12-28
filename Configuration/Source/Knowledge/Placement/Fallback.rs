//! # Knowledge::Placement::Fallback: apply the placements through a read-only snapshot when the live store is locked

/// Apply the placements through a read-only snapshot when the live store is
/// locked by another process (e.g. `Rest Server`). Journal append is
/// best-effort; the snapshot is always removed.
pub(in crate::Knowledge::Cycle::Placement) fn Fn(
	Store:&Path,
) -> Result<usize, String> {

	let Snapshot = super::Snapshot::Fn(Store)?;

	let Result = (|| {
		let mut Rows = Store::Workflow::Placement::Read(&Snapshot)?;

		if Rows.is_empty() {
			Rows = Store::Workflow::Placement::Defaults();
		}

		let (Placed, Touched) = super::Apply::Fn(&Rows)?;

		let Digest = Projective::File::Digest_Of::Fn(&Touched.join(";"));

		let _ = Store::Flow::Reduction::Append::Fn(
			Store,

			"Placement::Apply",

			&Digest,

			&Touched,
		);

		Ok(Placed)
	})();

	let _ = std::fs::remove_file(&Snapshot);

	Result
}

use std::path::Path;
