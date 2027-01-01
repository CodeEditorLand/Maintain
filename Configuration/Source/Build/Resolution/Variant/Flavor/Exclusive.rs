//! # Build::Resolution::Variant::Flavor::Exclusive: The flavor overlays that cannot be selected together.

/// The flavor overlays that cannot be selected together.
pub(crate) const Const:&[&str] = &["RustOnly", "NodeFirst", "Full"];

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Const as Exclusive;
