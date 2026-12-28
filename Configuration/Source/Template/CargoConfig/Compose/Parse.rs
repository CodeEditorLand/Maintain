//! # Template::CargoConfig::Compose::Parse: parse a TOML source preserving comments and ordering

/// Parse a TOML source with `toml_edit`, preserving comments and ordering.
pub(in crate::Template::CargoConfig) fn Fn(
	Source:&str,

	Label:&str,
) -> Result<DocumentMut, String> {

	Source.parse::<DocumentMut>().map_err(|Cause| format!("{Label}: {Cause}"))
}

use toml_edit::DocumentMut;
