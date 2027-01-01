//! # Compile::Resolve: resolve a template source literal
//!
//! ## Contract
//!
//! - `Fn(Literal:&syn::LitStr) -> Result<PathBuf, syn::Error>`: resolves
//!   `Literal` against `CARGO_MANIFEST_DIR`, refusing a missing manifest or
//!   source file.
//!
//! ## Limits
//!
//! - Only checks `exists()`; directories are not refused.

/// Resolves `Literal` against `CARGO_MANIFEST_DIR`, refusing a missing
/// manifest or source file.
pub(super) fn Fn(Literal: &syn::LitStr) -> Result<PathBuf, syn::Error> {

	let Relative = Literal.value();

	let Manifest = match Hosted::Environment::Read::String("CARGO_MANIFEST_DIR")

	{
		Some(Item) => PathBuf::from(Item),

		None => {
			return Err(syn::Error::new(
				Literal.span(),

				"CARGO_MANIFEST_DIR is not set",
			));
		},
	};

	let Source = Manifest.join(&Relative);

	if !Source.exists() {
		return Err(syn::Error::new(
			Literal.span(),

			format!("Template source not found: {}", Source.display()),
		));
	}

	Ok(Source)
}

use std::path::PathBuf;
