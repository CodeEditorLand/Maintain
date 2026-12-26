//! # Template::NPMrc::Lines: the non-empty source lines in output order

/// Parse the source into key/value lines, preserving order.
pub(in crate::Template::NPMrc) fn Fn() -> Vec<&'static str> {

	super::Source::Const
		.lines()
		.filter(|Each| !Each.trim().is_empty())
		.collect()
}
