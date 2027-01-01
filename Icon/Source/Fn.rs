//! # Icon::Fn: the one icon entry point

/// Generate or check the icon set for one resolved variant.
pub fn Ensure(
	LandRoot: &std::path::Path,

	Variant: crate::Variant::IconVariant,

	Output: &std::path::Path,

	Prefix: &str,

	Mode: crate::Set::Mode,
) -> Result<crate::Set::Report, String> {

	let Source =
		LandRoot.join("Element").join("Mountain").join(Variant.Source_File());

	crate::Set::Generate(&Source, Variant, Output, Prefix, Mode)
}
