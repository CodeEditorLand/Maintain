//! # DeriveReverse::Reverse::Project::Protocol::Proxy: one selected `ExtHost*` proxy row
//!
//! ## Contract
//!
//! - `Struct`: one `ExtHost*` proxy row with its `ID` and shape `Interface`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Protocol`; the parent module owns
//!   the shared contract.

/// One selected `ExtHost*` proxy row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The proxy name (`createProxyIdentifier('ExtHostX')`).
	pub ID:String,

	/// The shape interface named in the type argument.
	pub Interface:String,
}
