//! # Build::Resolution::Variant::Flavor::Looks_Like_Flavor: Whether a requested value names a known flavor overlay.

/// Whether a requested value names a known flavor overlay.
pub(crate) fn Fn(Name:&str) -> bool {

	Name.split(['+', ',']).map(str::trim).filter(|Each| !Each.is_empty()).all(
		|Each| Flavors.iter().any(|Known| Known.eq_ignore_ascii_case(Each)),
	)
}

use crate::Build::Resolution::Variant::{
	Flavor::{
		Flavors::Const as Flavors,
	},
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Looks_Like_Flavor;
