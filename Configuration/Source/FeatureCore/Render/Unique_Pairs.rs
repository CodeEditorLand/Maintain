//! # FeatureCore::Render::Unique_Pairs: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Unique_Pairs` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Intern one capability pair list and return its `u16` index.
pub(super) fn Fn(
	Table: &mut Vec<Vec<(String, String)>>,

	Values: &BBTreeMap<String, String>,
) -> u16 {
	let Row: Vec<(String, String)> = Values
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	if let Some(Index) =
		Table.iter().position(|Each| Each.as_slice() == Row.as_slice())
	{
		return Index as u16;
	}

	let Index = Table.len();

	if Index > u16::MAX as usize {
		panic!("FeatureCore pair list table exceeds u16 column indices");
	}

	Table.push(Row);

	Index as u16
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
