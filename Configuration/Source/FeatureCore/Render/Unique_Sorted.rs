//! # FeatureCore::Render::Unique_Sorted: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Unique_Sorted` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Distinct strings in sorted order.
pub(super) fn Fn(Values: impl Iterator<Item = String>) -> Vec<String> {
	let mut Out: Vec<String> = Values.collect();

	Out.sort();

	Out.dedup();

	Out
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
