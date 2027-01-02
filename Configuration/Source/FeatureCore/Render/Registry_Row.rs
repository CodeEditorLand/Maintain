//! # FeatureCore::Render::Registry_Row: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Registry_Row` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Look up the registry row of one feature by its unique `(Owner, ID)` key.
pub(super) fn Fn(Owner: &str, ID: &str) -> Option<&'static FeatureRow> {
	::FeatureCore::Registry::Feature::Find_Of::Fn(Owner, ID)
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
