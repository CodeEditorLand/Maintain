//! # Grammar::Tree::Read::SurfaceRows: the unique surface rows of a surface table
//!
//! ## Contract
//!
//! - `Fn(File:&Path, Family:&str) -> syn::Result<Vec<String>>`: every unique
//!   `Surface: "..."` row in a Maintain-generated surface table, filtered to
//!   `Family` when it is non-empty.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Read`; the parent module owns the shared
//!   contract.

/// Every unique `Surface: "..."` row in a Maintain-generated surface table,
/// filtered to `Family` when it is non-empty.
///
/// The table repeats `SURFACES` rows inside its `NATIVE` handler table; one
/// row per distinct Surface is returned so `Implemented`/`Missing` count
/// unique surfaces only.
pub(crate) fn Fn(
	File:&std::path::Path,

	Family:&str,
) -> syn::Result<Vec<String>> {
	let Text = match std::fs::read_to_string(File) {
		Ok(Each) => Each,

		Err(Why) => {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("cannot read {}: {Why}", File.display()),
			));
		},
	};

	let mut Rows:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Rest = match Trimmed.strip_prefix("Surface:") {
			Some(Each) => Each.trim(),

			None => continue,
		};

		let Rest = match Rest.strip_prefix('"') {
			Some(Each) => Each,

			None => continue,
		};

		let End = match Rest.find('"') {
			Some(Each) => Each,

			None => continue,
		};

		let Row = &Rest[..End];

		if Family.is_empty()
			|| Row == Family
			|| Row.starts_with(&format!("{Family}/"))
		{
			Rows.push(Row.to_string());
		}
	}

	Rows.sort();

	Rows.dedup();

	Ok(Rows)
}
