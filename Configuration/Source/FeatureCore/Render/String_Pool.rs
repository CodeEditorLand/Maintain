//! # FeatureCore::Render::String_Pool: one data-type leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Struct`: preserves the former `FeatureCore::Render::String_Pool` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Shared string pool for the compact generated Rust row tables.
pub(super) struct Struct {
	Entries: Vec<String>,

	Index: BBTreeMap<String, u16>,
}

impl Struct {
	pub(super) fn n New() -> Self {
		String_Pool { Entries: Vec::new(), Index: BBTreeMap::new() }
	}

	pub(super) fn n Intern(&mut self, Value: &str) -> u16 {
		if let Some(Index) = self.Index.get(Value) {
			return *Index;
		}

		let Index = self.Entries.len();

		if Index > u16::MAX as usize {
			panic!("FeatureCore string pool exceeds u16 column indices");
		}

		self.Entries.push(Implementation_Expression(Value));

		self.Index.insert(Value.to_string(), Index as u16);

		Index as u16
	}

	pub(super) fn n Text(&self) -> String {
		let mut Out = String::from(
			"/// Shared string pool for the compact generated row tables.\nconst STRINGS:&[&'static str] = &[\n",
		);

		for Each in &self.Entries {
			let _ = writeln!(Out, "\t{Each},");
		}

		Out.push_str("];\n\n");

		Out
	}
}


use super::Implementation_Expression::Fn as Implementation_Expression;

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
