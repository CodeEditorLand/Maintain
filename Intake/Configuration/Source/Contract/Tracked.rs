//! # Intake::Contract::Tracked: the tracked build environment variables
//!
//! ## Contract
//!
//! - `Const:&[&str]`: the environment variables whose change must re-run the
//!   build script.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Contract`; the parent module owns the shared
//!   contract.

/// The environment variables whose change must re-run the build script.
pub const Const:&[&str] = &[
	"LAND_QUERY_MODE",

	"LAND_MAINTAIN",

	"LAND_EDITOR",

	"LAND_EDITOR_PIN",

	"LAND_KNOWLEDGE",

	"LAND_MOUNTAIN_RECEIPT",
];
