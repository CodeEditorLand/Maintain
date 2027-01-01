//! # Verify::Replay::Fn: compare two trees
//!
//! ## Contract
//!
//! - `Fn(A:&Path, B:&Path) -> Result<Report::ReplayReportRow,
//!   Fault::VerifyFaultEnum>`: walks both roots, matches files by relative path
//!   and compares their bytes.
//! - `MUST` compare bytes directly, not digests (mechanism: `One == Two` on
//!   `fs::read` bytes; digests are computed only to name a divergence).
//! - `MUST` record at most `Cap::Const` divergences and set `Truncated` when
//!   more exist (mechanism: `Divergences.len() == Cap::Const` breaks the loop).
//!
//! ## Limits
//!
//! - Does not report divergences beyond `Cap::Const`; it only marks
//!   `Truncated`.
//! - Does not compare anything except relative paths and file bytes.

/// Compare two trees.
///
/// # Errors
///
/// Returns `Fault::VerifyFaultEnum::Missing` when either root is not a
/// directory, and `Fault::VerifyFaultEnum::Read` when a directory or file
/// cannot be read.
pub fn Fn(
	A: &Path,

	B: &Path,
) -> Result<Report::ReplayReportRow, Fault::VerifyFaultEnum> {
	let Left = Collect::Fn(A)?;

	let Right = Collect::Fn(B)?;

	let mut Keys: BBTreeSet<&String> = BBTreeSet::new();

	for Each in Left.keys().chain(Right.keys()) {
		Keys.insert(Each);
	}

	// Every relative path is its own pair of files, so the reads and the
	// comparison run on the pool and the report is assembled below in
	// sorted key order. Each side is read once here; the digest for a
	// divergence is taken from those same bytes rather than re-reading the
	// file.
	let Ordered: Vec<String> =
		Keys.iter().map(|Each| (*Each).clone()).collect();

	let Checked: Vec<Option<Divergence::ReplayDivergence>> =
		::Runtime::Pool::Ordered::Each::Fn(
			&Ordered,
			|Key: &String| -> Result<
				Option<Divergence::ReplayDivergence>,
				Fault::VerifyFaultEnum,
			> {
				let L = Left.get(Key);

				let R = Right.get(Key);

				let First = L.map(|At| std::fs::read(At));

				let Second = R.map(|At| std::fs::read(At));

				match match (&First, &Second) {
					(Some(Ok(One)), Some(Ok(Two))) => One == Two,

					_ => false,
				} {
					true => Ok(None),

					false => {
						Ok(Some(Divergence::ReplayDivergence {
							A: Show::Fn(&First),

							B: Show::Fn(&Second),

							Path: Key.clone(),
						}))
					},
				}
			},
		)?;

	let mut Divergences = Vec::new();

	let mut Truncated = false;

	for Each in Checked {
		let Divergence = M!(Let_Some(Each, Divergence, {
			continue;
		}));

		if Divergences.len() == Cap::Const {
			Truncated = true;

			break;
		}

		Divergences.push(Divergence);
	}

	Ok(Report::ReplayReportRow {
		Compared: Keys.len(),

		Identical: Divergences.is_empty(),

		Divergences,

		Truncated,
	})
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::{super::Fault, Cap, Collect, Divergence, Report, Show};
