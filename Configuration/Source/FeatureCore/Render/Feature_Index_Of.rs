//! # FeatureCore::Render::Feature_Index_Of: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Feature_Index_Of` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Registry feature index of one profile feature identifier.
pub(super) fn Fn(
	Index: &BBTreeMap<String, usize>,

	Profile: &str,

	ID: &str,
) -> usize {
	match Index.get(ID) {
		Some(Found) => *Found,

		None => {
			panic!(
				"profile `{Profile}` references feature `{ID}` missing from the feature registry"
			)
		},
	}
}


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
