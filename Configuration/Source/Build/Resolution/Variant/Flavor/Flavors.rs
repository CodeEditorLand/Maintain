//! # Build::Resolution::Variant::Flavor::Flavors: The flavor overlays this resolver knows how to load.

/// The flavor overlays this resolver knows how to load.
pub(crate) const Const:&[&str] =
	&["RustOnly", "NodeFirst", "Full", "Bundled", "Reactor"];

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Const as Flavors;
