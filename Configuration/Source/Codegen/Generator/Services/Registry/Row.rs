//! # Codegen::Generator::Services::Registry::Row: one typed service registry row
//!
//! ## Contract
//!
//! - `Struct`: one `__CEL_SERVICES__` bag key, its generated Rust identifier
//!   and the Rest fact identity behind it (empty strings for an authored key).

/// One typed service registry row.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The exact `__CEL_SERVICES__` bag key.
	pub Key:String,

	/// The generated Rust enum variant name.
	pub Identifier:String,

	/// The Rest `services` fact ID, or an empty string for an authored key.
	pub ServiceID:String,

	/// The upstream service symbol, or an empty string for an authored key.
	pub Symbol:String,

	/// The tree-relative module declaring the service, or an empty string.
	pub Module:String,
}
