//! # Grammar::Template::TemplatePath: read one named path of a declaration
//!
//! ## Contract
//!
//! - `Fn(Input:ParseStream, Wanted:&str) -> syn::Result<syn::Path>`: read one
//!   named path of a `Template!` declaration.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Template`; the parent module owns the shared
//!   contract.

/// Read one named path of a `Template!` declaration.
pub(crate) fn Fn(
	Input: syn::parse::ParseStream,

	Wanted: &str,
) -> syn::Result<syn::Path> {
	let Key: syn::Ident = Input.parse()?;

	if Key != Wanted {
		return Err(syn::Error::new(
			Key.span(),
			format!("expected `{Wanted}`"),
		));
	}

	Input.parse::<syn::Token![:]>()?;

	Input.parse()
}
