//! # Boundary::Contract::ForbiddenDeps: crates Maintain must never depend on
//!
//! ## Contract
//!
//! - `Const:[&str; 16]`: crates Maintain must never depend on (`Water`,
//!   `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`, `Coverage`,
//!   `Parity`, `Reverse`, `Flow`, `Addon`, `Script`, `Keys`, `Research`,
//!   `Driver`); `Water` is a retired research archive excluded from the root
//!   Cargo workspace and stays in the forbidden list. The active leaf crate
//!   `Compile` (`Element/Maintain/Compile`) is allowed: the old Water-era
//!   `Compile` token collided with that leaf crate.
//!
//! ## Limits
//!
//! - A constant list; `Manifest::Deps_Of::Fn` reads it.

/// Crates Maintain must never depend on.
pub const Const:[&str; 16] = [
	"Water",
	"Schema",
	"Policy",
	"Extension",
	"Harness",
	"Oracle",
	"Shock",
	"Coverage",
	"Parity",
	"Reverse",
	"Flow",
	"Addon",
	"Script",
	"Keys",
	"Research",
	"Driver",
];
