//! # FeatureCore::Render::Intern_String: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Intern_String` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Intern one shared profile string into the generated profile string pool.
pub(super) fn Fn(
	Pool: &mut Vec<String>,

	Index: &mut BBTreeMap<String, usize>,

	Value: &str,
) -> usize {
	if let Some(Found) = Index.get(Value) {
		return *Found;
	}

	let Position = Pool.len();

	Pool.push(Value.to_string());

	Index.insert(Value.to_string(), Position);

	Position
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
