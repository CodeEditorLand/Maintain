//! # FeatureCore::Render::Render_TS: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Render_TS` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Render the generated Sky TypeScript defines compatibility projection: a
/// re-export of the Common runtime capability API (one generated projection,
/// no second per-profile table).
pub fn Fn(Core: &Core) -> String {
	let Schema_Text = Core.Schema.as_str();

	::Generator::Render::Template::Fill(
		include_str!("TypeScript.template"),
		&[
			("CLASSIFICATION", ::FeatureCore::Model::Runtime_Classification),
			("SCHEMA_TEXT", Schema_Text),
		],
	)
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
