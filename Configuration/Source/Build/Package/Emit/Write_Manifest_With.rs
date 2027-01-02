//! # Build::Package::Emit::Write_Manifest_With: write manifest and sums reusing known digests
//!
//! ## Contract
//!
//! - `Fn(Manifest, Known)`: render pretty JSON with a trailing newline, write
//!   `BUILD.json` and canonical checksum lines through
//!   `Hosted::File::Writes::WriteChangedBytes`, reusing known app-tree digests and the
//!   rendered manifest digest when supplied, and return the written digests.
//!
//! ## Limits
//!
//! - Writer only; checksum collection stays in `Checksum`.

/// Write the manifest and checksum files, reusing known app-tree digests and
/// leaving byte-identical package files untouched.
pub(in crate::Build::Package) fn Fn(
	Manifest: &Package_Manifest,

	Known: Option<&BBTreeMap<String, String>>,
) -> Result<Outcome, String> {
	let Package_Root = PathBuf::from(&Manifest.Package_Root);

	let Text = super::Render_Manifest::Fn(Manifest)?;

	let Manifest_SHA256 =
		crate::Build::Package::Checksum::Digest(Text.as_bytes());

	Hosted::File::Writes::WriteChangedBytes::Fn(
		&Package_Root.join(Manifest_File),
		Text.as_bytes(),
	)?;

	let _ =
		Hosted::Scan::Cache::Invalidate_Any(&Package_Root.join(Manifest_File));

	let Rows = match Known {
		Some(Known) => {
			crate::Build::Package::Checksum::Collect_Rows_Known(
				&Package_Root,
				Known,
				&Manifest_SHA256,
			)?
		},

		None => crate::Build::Package::Checksum::Collect_Rows(&Package_Root)?,
	};

	let Lines = crate::Build::Package::Checksum::Render_Lines(&Rows);

	Hosted::File::Writes::WriteChangedBytes::Fn(
		&Package_Root.join(Sums_File),
		Lines.as_bytes(),
	)?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Package_Root.join(Sums_File));

	Ok(super::Outcome::Struct {
		Manifest: Manifest.clone(),

		Manifest_SHA256,

		Sums_SHA256: crate::Build::Package::Checksum::Digest(Lines.as_bytes()),

		Sums_Entries: Rows.len(),
	})
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use crate::Build::Package::Schema::{Manifest_File, Package_Manifest, Sums_File};
