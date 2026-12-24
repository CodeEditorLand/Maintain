//! # Template::TsconfigCheck::Source: the shared `tsconfig.check.json` source

/// The shared `tsconfig.check.json` source.
pub(in crate::Template::TsconfigCheck) const Const:&str =
	include_str!("Source.json.template");
