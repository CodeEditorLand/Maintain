//! # Derive::Relay::Record::Claim: One `(Domain, Pattern, Kind)` row.
//!
//! ## Contract
//!
//! - `Struct`: One `(Domain, Pattern, Kind)` row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared
//!   contract.

/// One `(Domain, Pattern, Kind)` row.
pub struct Struct {

	/// The owning effect domain.
	pub Domain:String,

	/// The exact, prefix or suffix method pattern.
	pub Pattern:String,

	/// The match kind: `Exact`, `Prefix`, `Suffix` or `Gate`.
	pub Kind:String,
}
