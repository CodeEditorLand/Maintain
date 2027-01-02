//! # FeatureCore::Render::Selectors: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Selectors` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// The `ReactorFeature` / `NonReactorFeature` Cargo-feature selectors of one
/// registry row.
pub(super) fn Fn(Row: &FeatureRow) -> (&'static str, &'static str) {
	if Resolve::Is_Reactor_Feature(Row) { (Row.ID, "") } else { ("", Row.ID) }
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
