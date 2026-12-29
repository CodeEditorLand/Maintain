//! # Boundary::Contract::ForbiddenDeps: crates Maintain must never depend on
//!
//! ## Contract
//!
//! - `Const:[&str; 17]`: crates Maintain must never depend on (`Water`,
//!   `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`, `Coverage`,
//!   `Parity`, `Reverse`, `Flow`, `Addon`, `Script`, `Compile`, `Keys`,
//!   `Research`, `Driver`); `Water` is a retired research archive excluded
//!   from the root Cargo workspace and stays in the forbidden list.
//!
//! ## Limits
//!
//! - A constant list; `Manifest::Deps_Of::Fn` reads it.

/// Crates Maintain must never depend on.
pub const Const:[&str; 17] = [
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
	"Compile",
	"Keys",
	"Research",
	"Driver",
];
