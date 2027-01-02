//! # FeatureCore::Render::Render_Capability_TS: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Render_Capability_TS` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Render the compact Common TypeScript capability/tier vocabulary module:
/// capability names, domains, defaults, allowed values and pure capability
/// queries. `Runtime.ts` re-exports it so existing imports keep working, and
/// constant-only consumers (Wind's Tauri main-process tier modules) import it
/// directly without evaluating the full profile/feature tables.
pub fn Fn(Core: &Core) -> String {
	let mut Capability_Object = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Object.push_str(",\n");
		}

		let _ = write!(Capability_Object, "\t{}: {}", Each.Name, R(&Each.Name));
	}

	let mut Capability_Domain_Names: Vec<String> = Vec::new();

	let mut Capability_Domain_Index: BBTreeMap<String, usize> =
		BBTreeMap::new();

	let mut Capability_Domain_Indices: Vec<usize> = Vec::new();

	for Each in &Core.Capabilities {
		let Position = match Capability_Domain_Index.get(&Each.Domain) {
			Some(Found) => *Found,

			None => {
				let Position = Capability_Domain_Names.len();

				Capability_Domain_Names.push(Each.Domain.clone());

				Capability_Domain_Index.insert(Each.Domain.clone(), Position);

				Position
			},
		};

		Capability_Domain_Indices.push(Position);
	}

	let mut Capability_Domain_Name_Text = String::new();

	for (Index, Each) in Capability_Domain_Names.iter().enumerate() {
		if Index > 0 {
			Capability_Domain_Name_Text.push_str(", ");
		}

		Capability_Domain_Name_Text.push_str(&R(Each));
	}

	let mut Capability_Domain_Index_Text = String::new();

	for (Index, Each) in Capability_Domain_Indices.iter().enumerate() {
		if Index > 0 {
			Capability_Domain_Index_Text.push_str(", ");
		}

		let _ = write!(Capability_Domain_Index_Text, "{Each}");
	}

	let mut Capability_Default_Indices: Vec<usize> = Vec::new();

	for Each in &Core.Capabilities {
		let Position = match Each
			.Values
			.iter()
			.position(|Allowed| Allowed == &Each.Default)
		{
			Some(Position) => Position,

			None => {
				panic!(
					"capability `{}` default `{}` is not an allowed value",
					Each.Name, Each.Default
				)
			},
		};

		Capability_Default_Indices.push(Position);
	}

	let mut Capability_Default_Index_Text = String::new();

	for (Index, Each) in Capability_Default_Indices.iter().enumerate() {
		if Index > 0 {
			Capability_Default_Index_Text.push_str(", ");
		}

		let _ = write!(Capability_Default_Index_Text, "{Each}");
	}

	let mut Capability_Value_Rows = String::new();

	for (Index, Each) in Core.Capabilities.iter().enumerate() {
		if Index > 0 {
			Capability_Value_Rows.push_str(", ");
		}

		Capability_Value_Rows.push('[');

		for (Value_Index, Value) in Each.Values.iter().enumerate() {
			if Value_Index > 0 {
				Capability_Value_Rows.push_str(", ");
			}

			Capability_Value_Rows.push_str(&R(Value));
		}

		Capability_Value_Rows.push(']');
	}

	let Schema_Text = Core.Schema.as_str();

	let Schema = R(&Core.Schema);

	::Generator::Render::Template::Fill(
		include_str!("TypeScriptCapability.template"),
		&[
			("CLASSIFICATION", ::FeatureCore::Model::Runtime_Classification),
			("SCHEMA_TEXT", Schema_Text),
			("SCHEMA", Schema.as_str()),
			("CAPABILITY_NAME_OBJECT", Capability_Object.as_str()),
			("CAPABILITY_DOMAIN_NAMES", Capability_Domain_Name_Text.as_str()),
			(
				"CAPABILITY_DOMAIN_INDICES",
				Capability_Domain_Index_Text.as_str(),
			),
			(
				"CAPABILITY_DEFAULT_INDICES",
				Capability_Default_Index_Text.as_str(),
			),
			("CAPABILITY_VALUE_ROWS", Capability_Value_Rows.as_str()),
		],
	)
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
