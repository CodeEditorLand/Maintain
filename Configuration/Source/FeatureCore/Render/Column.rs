//! # FeatureCore::Render::Column: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Column` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Emit one packed `u16` column constant.
pub(super) fn Fn(Name: &str, Values: &[u16]) -> String {
	let mut Out = format!("const {Name}:&[u16] = &[\n");

	for Chunk in Values.chunks(32) {
		let Line: Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Out, "\t{},", Line.join(", "));
	}

	Out.push_str("];\n\n");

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
