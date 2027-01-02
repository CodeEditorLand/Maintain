//! # FeatureCore::Render::Pair_Lists: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Pair_Lists` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Emit one shared capability pair list table.
pub(super) fn Fn(Name: &str, Table: &[Vec<(String, String)>]) -> String {
	let mut Out = format!(
		"const {Name}:&[&'static [(&'static str, &'static str)]] = &[\n"
	);

	for Row in Table {
		let Items: Vec<String> = Row
			.iter()
			.map(|(Key, Value)| format!("({}, {})", R(Key), R(Value)))
			.collect();

		let _ = writeln!(Out, "\t&[{}],", Items.join(", "));
	}

	Out.push_str("];\n\n");

	Out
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
