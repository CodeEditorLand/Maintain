//! # Runtime::Root::Fn::Fn: walk up until the Land root is found

/// Walk up from `MAINTAIN_ROOT`, or the working directory, until the Land
/// root is found (through `Hosted::Workspace::Root::Walk`).
///
/// # Errors
///
/// Returns `Enum::Refused` when neither `MAINTAIN_ROOT` nor the working
/// directory names a start, or when the walk reaches the file-system root
/// without `Marker`; returns `Enum::IO` when the start cannot be
/// canonicalized.
pub fn Fn() -> ErrorResultType<PathBuf> {
	// The caller says where to look, or the process does. `CARGO_MANIFEST_DIR`
	// is deliberately not consulted: it is set only for a child cargo launches,
	// it encodes this crate's depth in the tree (`../..`), and it makes the
	// answer depend on how the binary was started rather than where it is.
	// Walking up from the working directory already finds the root for every
	// invocation inside the tree; an explicit override covers the one case
	// where the working directory is outside it.
	let Start = Hosted::Environment::Read::OS("MAINTAIN_ROOT")
		.map(PathBuf::from)
		.or_else(|| std::env::current_dir().ok())
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(
				"no starting directory is known".to_string(),
			)
		})?;

	let Candidate =
		dunce::canonicalize(&Start).map_err(RuntimeErrorEnum::IO)?;

	match Hosted::Workspace::Root::Walk(&Candidate) {
		Some(Root) => Ok(Root),

		None => Err(RuntimeErrorEnum::Refused(format!(
			"no {} above {}",
			super::Marker::Const,
			Start.display()
		))),
	}
}

use std::path::PathBuf;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
