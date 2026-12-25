//! # Template::CargoConfig::Source::Head: the shared head source

/// The shared head source, before the per-Element hot-crate tables.
pub(in crate::Template::CargoConfig) const Const:&str =
	include_str!("../Head.toml");
