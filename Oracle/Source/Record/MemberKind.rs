//! # Oracle::Record::MemberKind: what kind of member a declaration carries
//!
//! ## Contract
//!
//! - `RecordMemberKind`: what kind of member a declaration carries.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// What kind of member a declaration carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RecordMemberKind {

	/// A method or function signature.
	Method,

	/// A class constructor.
	Constructor,

	/// A property or object-literal member.
	Property,

	/// An enum member.
	EnumMember,
}

use serde::Serialize;
