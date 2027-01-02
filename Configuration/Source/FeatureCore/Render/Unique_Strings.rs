//! # FeatureCore::Render::Unique_Strings: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Unique_Strings` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Intern one `&'static [&'static str]` list and return its `u16` index.
pub(super) fn Fn(Table: &mut Vec<Vec<String>>, Values: &[String]) -> u16 {
	if let Some(Index) = Table.iter().position(|Each| Each.as_slice() == Values)
	{
		return Index as u16;
	}

	let Index = Table.len();

	if Index > u16::MAX as usize {
		panic!("FeatureCore string list table exceeds u16 column indices");
	}

	Table.push(Values.to_vec());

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
