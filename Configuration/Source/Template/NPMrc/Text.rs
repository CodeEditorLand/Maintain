//! # Template::NPMrc::Text: resolve the canonical `.npmrc` text

/// Resolve the canonical `.npmrc` text.
///
/// # Errors
///
/// Returns the Topcoat render error when the view cannot be resolved.
pub fn Fn() -> Result<String, String> {

	super::super::Render::Fn(super::Template::Fn())
}
