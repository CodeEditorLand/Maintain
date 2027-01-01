//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Target: A channel target an expression resolves to.
//!
//! ## Contract
//!
//! - `Enum`: a channel target an expression resolves to.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit`; the parent module owns
//!   the shared contract.

/// A channel target an expression resolves to.
#[derive(Clone)]
pub enum Enum {

	/// One concrete `sky://` wire.
	Wire(String),

	/// The literal prefix of a `format!` channel, completed at run time.
	Prefix(String),

	/// Every concrete target a `match` expression's arms resolve to.
	Many(Vec<Enum>),
}

#[path = "Target/Sky.rs"]
pub mod Sky;
