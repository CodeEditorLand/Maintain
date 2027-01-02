//! # FeatureCore::Render::Implementation_Expression: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Implementation_Expression` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// A Rust expression for one implementation string: the shared defaults
/// reference the generated constants so each long literal appears once.
pub(super) fn Fn(Text: &str) -> String {
	if Text == ::FeatureCore::Model::Shim_Non_Reactor {
		String::from("SHIM_NON_REACTOR")
	} else if Text == ::FeatureCore::Model::Shim_Reactor {
		String::from("SHIM_REACTOR")
	} else if Text == ::FeatureCore::Model::Host_Non_Reactor {
		String::from("HOST_NON_REACTOR")
	} else if Text == ::FeatureCore::Model::Host_Reactor {
		String::from("HOST_REACTOR")
	} else {
		R(Text)
	}
}


use super::R::Fn as R;

use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
