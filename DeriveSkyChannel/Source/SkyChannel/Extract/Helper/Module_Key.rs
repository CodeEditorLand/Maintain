//! # DeriveSkyChannel::SkyChannel::Extract::Helper::Module_Key: The module path a repository-relative source file names.
//!
//! ## Contract
//!
//! - `Fn`: the module path a repository-relative source file names: the path
//!   after `Configuration/Source/`, without `.rs`, with `::` separators.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Helper`; the parent module owns
//!   the shared contract.

/// The module path a repository-relative source file names: the path after
/// `Configuration/Source/`, without `.rs`, with `::` separators.
pub fn Fn(File:&str) -> Option<String> {

	let Normalized = Hosted::Path::Slash::Fn(File);

	let Relative = match Normalized.find("Configuration/Source/") {
		Some(At) => &Normalized[At + "Configuration/Source/".len()..],

		None => Normalized.as_str(),
	};

	let Stem = Relative.strip_suffix(".rs")?;

	Some(Stem.replace('/', "::"))
}
