//! # Registry::Codegen::Run::Profiles: dispatch the Profiles codegen verb
//!
//! ## Contract
//!
//! - `Fn(Root, DryRun)`: calls the generator crate entry point for the
//!   `Profiles` verb and returns whether any artefact changed.
//!
//! ## Limits
//!
//! - Dispatch only; the generator crate owns its work.

/// Run one codegen verb and return whether any artefact changed.
pub(crate) fn Fn(Root: &Path, DryRun: bool) -> ErrorResultType<bool> {
	crate::Template::Profiles::Project::Fn(Root, DryRun)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
