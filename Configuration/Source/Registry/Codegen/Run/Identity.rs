//! # Registry::Codegen::Run::Identity: dispatch the Identity codegen verb
//!
//! ## Contract
//!
//! - `Fn(Root, DryRun)`: calls the generator crate entry point for the
//!   `Identity` verb and returns whether any artefact changed.
//!
//! ## Limits
//!
//! - Dispatch only; the generator crate owns its work.

/// Run one codegen verb and return whether any artefact changed.
pub(crate) fn Fn(Root: &Path, DryRun: bool) -> ErrorResultType<bool> {
	::CodegenIdentity::Identity::Fn::Fn(Root, DryRun)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
