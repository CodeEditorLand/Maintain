//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Resolve::Same: Whether two targets name the same wire, prefix or arm set.
//!
//! ## Contract
//!
//! - `Fn`: whether two targets name the same wire, prefix or arm set.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Resolve`; the
//!   parent module owns the shared contract.

/// Whether two targets name the same wire, prefix or arm set.
pub fn Fn(Left: &Enum, Right: &Enum) -> bool {
	match (Left, Right) {
		(Enum::Wire(Left), Enum::Wire(Right)) => Left == Right,

		(Enum::Prefix(Left), Enum::Prefix(Right)) => Left == Right,

		(Enum::Many(Left), Enum::Many(Right)) => {
			Left.len() == Right.len()
				&& Left.iter().zip(Right).all(|(Left, Right)| Fn(Left, Right))
		},

		_ => false,
	}
}

use crate::SkyChannel::Extract::Emit::Target::Enum;
