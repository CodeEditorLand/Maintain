//! # Registry::Codegen::Run::EnvironmentDescriptor: dispatch the EnvironmentDescriptor codegen verb
//!
//! ## Contract
//!
//! - `Fn(Root, DryRun)`: calls the generator crate entry point for the
//!   `EnvironmentDescriptor` verb and returns whether any artefact changed.
//!
//! ## Limits
//!
//! - Dispatch only; the generator crate owns its work.

/// Run one codegen verb and return whether any artefact changed.
pub(crate) fn Fn(
	Root: &Path,

	DryRun: bool,
) -> ErrorResultType<bool> {
	::CodegenEnvironmentDescriptor::EnvironmentDescriptor::Fn(Root, DryRun)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
