//! # Oracle::Record::Coverage: where a member came from
//!
//! ## Contract
//!
//! - `RecordCoverageEnum`: where a member came from: declared on the type itself or inherited
//!   from a base declared in the same file.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// Where a member came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RecordCoverageEnum {

	/// Declared on the type itself.
	Declared,

	/// Inherited from a base declared in the same file.
	Inherited,
}

use serde::Serialize;
