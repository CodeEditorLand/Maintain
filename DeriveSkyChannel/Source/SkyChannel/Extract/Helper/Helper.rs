//! # DeriveSkyChannel::SkyChannel::Extract::Helper::Helper: One `...::<Module>::Fn` path reference that may name an emitting helper.
//!
//! ## Contract
//!
//! - `Struct`: one `...::<Module>::Fn` path reference that may name an emitting
//!   helper.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Helper`; the parent module owns
//!   the shared contract.

/// One `...::<Module>::Fn` path reference that may name an emitting helper.
pub struct Struct {
	/// The repository-relative file the reference was read from.
	pub File:String,

	/// The path segments before the final `Fn`.
	pub Path:Vec<String>,
}
