//! # Derive::IPC::Project::Operation::ImplCanonicalValue: canonical value marker
//!
//! ## Contract
//!
//! - `impl Identity::Canonical::Value for Struct`: the operation record's
//!   declaration order is its canonical byte order.
//!
//! ## Limits
//!
//! - A marker implementation only; the canonical bytes come from the field
//!   order of the record.

impl Identity::Canonical::Value for ProjectOperationRow {}

use super::ProjectOperationRow;
