//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::ProviderTypeVariants: parse the explicit-discriminant provider-type variant names
//!
//! ## Contract
//!
//! - `Fn(Text) -> Result<Vec<String>, String>`: parses the typed owner source
//!   and returns the variant names of its single enum that carries explicit
//!   discriminants; a source with none or more than one is refused.
//! - `MUST` read the typed owner source; no variant list is authored here.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// Parse the provider-type variant names with explicit discriminants from the
/// typed owner source.
///
/// The typed owner declares exactly one top-level enum, so the variant set is
/// read from that enum without naming its identifier here; a source with no
/// discriminator enum or more than one is refused.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Text: &str,
) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Text).map_err(|Error| {
		format!(
			"surface-descriptor: ProviderType source is not valid Rust: {Error}"
		)
	})?;

	let mut Found: Vec<Vec<String>> = Vec::new();

	for Item in File.items {
		let syn::Item::Enum(Item) = Item else {
			continue;
		};

		let Variants: Vec<String> = Item
			.variants
			.into_iter()
			.filter(|Variant| Variant.discriminant.is_some())
			.map(|Variant| Variant.ident.to_string())
			.collect();

		if !Variants.is_empty() {
			Found.push(Variants);
		}
	}

	match Found.len() {
		1 => Ok(Found.remove(0)),

		0 => {
			Err(String::from(
				"surface-descriptor: ProviderType source declares no enum with explicit discriminants",
			))
		},

		_ => {
			Err(String::from(
				"surface-descriptor: ProviderType source declares more than one enum with explicit discriminants",
			))
		},
	}
}
