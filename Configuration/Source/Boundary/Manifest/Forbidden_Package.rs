//! # Boundary::Manifest::Forbidden_Package: package-name boundary test
//!
//! ## Contract
//!
//! - `Fn(Name) -> bool`: whether a package name crosses the research/keys/Water
//!   boundary.
//!
//! ## Limits
//!
//! - Reads `Contract::ForbiddenPackageTokens::Const`; `researchkeys` is refused
//!   regardless of separators.

/// Whether a package name crosses the research/keys/Water boundary.
pub(in crate::Boundary) fn Fn(Name:&str) -> bool {

	let Lower = Name.to_ascii_lowercase();

	if {
		let Eliminated:String =
			Lower.chars().filter(|Each| Each.is_ascii_alphanumeric()).collect();

		Eliminated
	}
	.contains("researchkeys")

	{
		return true;
	}

	Lower
		.split(|Each:char| !Each.is_ascii_alphanumeric())
		.any(|Each| ForbiddenPackageTokens::Const.contains(&Each))
}

use super::super::Contract::ForbiddenPackageTokens;
