//! # Template::CargoConfig::Source::Tail: the shared tail source

/// The shared tail source, from the target toolchain tables to the end.
pub(in crate::CargoConfig) const Const: &str = include_str!("../Tail.toml");
