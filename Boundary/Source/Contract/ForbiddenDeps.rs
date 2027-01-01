//! # Boundary::Contract::ForbiddenDeps: crates Maintain must never depend on
//!
//! ## Contract
//!
//! - `Const:[&str; 15]`: crates Maintain must never depend on (`Water`,
//!   `Schema`, `Policy`, `Extension`, `Harness`, `Shock`, `Coverage`, `Parity`,
//!   `Reverse`, `Flow`, `Addon`, `Script`, `Keys`, `Research`, `Driver`);
//!   `Water` is a retired research archive excluded from the root Cargo
//!   workspace and stays in the forbidden list. The active leaf crates
//!   `Compile` (`Element/Maintain/Compile`) and `Oracle`
//!   (`Element/Maintain/Oracle`) are allowed: the old Water-era tokens collided
//!   with those leaf crates.
//!
//! ## Limits
//!
//! - A constant list; `Manifest::Deps_Of::Fn` reads it.

/// Crates Maintain must never depend on.
pub const Const:[&str; 15] = [
	"Water",

	"Schema",

	"Policy",

	"Extension",

	"Harness",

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
