//! # CodegenOutput::Output::Tier::Table::Mirrors: the Elements that carry a tier mirror
//!
//! ## Contract
//!
//! - `Const`: the Elements that carry a generated mirror and their target
//!   paths; only Wind still reads the tier table.

/// The Elements that carry a generated mirror and their target paths; only
/// Wind still reads the tier table.
pub const Const:&[(&str, &str)] =
	&[("Wind", "Element/Wind/Source/Utility/Tier.ts")];
