//! # Oracle::Record::Kind: what kind of declaration a top-level statement is
//!
//! ## Contract
//!
//! - `RecordKindEnum`: what kind of declaration a top-level statement is.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// What kind of declaration a top-level statement is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RecordKindEnum {

	/// An interface declaration.
	Interface,

	/// A class declaration.
	Class,

	/// An enum declaration.
	Enum,

	/// A type alias declaration.
	TypeAlias,

	/// A function declaration.
	Function,

	/// A variable declaration binding an object literal.
	Variable,
}

use serde::Serialize;
