//! # Derive::IPC::Project::Operation::ImplCanonicalSealed: sealed canonical marker
//!
//! ## Contract
//!
//! - `impl Identity::Canonical::sealed::Sealed for Struct`: marks the operation
//!   record as canonicalisable.
//!
//! ## Limits
//!
//! - A marker implementation only.

impl Identity::Canonical::sealed::Sealed for ProjectOperationRow {}

use super::ProjectOperationRow;
