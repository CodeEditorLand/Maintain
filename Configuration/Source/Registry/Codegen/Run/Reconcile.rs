//! # Registry::Codegen::Run::Reconcile: dispatch the Reconcile codegen verb
//!
//! ## Contract
//!
//! - `Fn(Root, DryRun)`: calls the generator crate entry point for the
//!   `Reconcile` verb and returns whether any artefact changed.
//!
//! ## Limits
//!
//! - Dispatch only; the generator crate owns its work.

/// Run one codegen verb and return whether any artefact changed.
pub(crate) fn Fn(Root: &Path, _DryRun: bool) -> ErrorResultType<bool> {
	crate::Codegen::Engine::Reconcile::Fn(Root)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
