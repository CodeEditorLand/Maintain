//! # Template::CargoConfig::Source::Head: the shared head source

/// The shared head source, owning the workspace `[profile.dev.package.*]`
/// tables.
pub(in crate::Template::CargoConfig) const Const:&str =
	include_str!("../Head.toml");
