//! # Knowledge::Workaround: declare the workaround rows Maintain authors
//!
//! ## What this is
//!
//! The `Workaround` rows Maintain writes into the knowledge store: one record
//! per declared symptom kept because a walker, digester, deriver or owner is
//! still improper, with its kind, regime, cause, retirement condition, witness
//! and evidence.
//!
//! ## Why it exists
//!
//! A workaround kept only in code is invisible debt. Maintain owns discovery
//! and derivation, so the declared rows are authored here and written through
//! `Store::Workaround::Write_With` with coverage counters; each Element then
//! renders its own `Model/Workarounds.md` from the store.
//!
//! ## What it refuses
//!
//! - A row without a cause, retirement condition or witness: refused by
//!   `Store::Workaround::Validate` at write.
//! - A regime token outside the declared `Backplane::Regime` axes: refused by
//!   the same validation.
//! - A silent skip: the write reports the count it wrote.

use std::path::Path;

use Store::Workaround::Type;

/// The declared workaround rows.
pub fn Rows() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("Rest/Extension.Shared_Alias"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Extension/Packages.rs",
			),

			Mechanism:String::from("substitute"),

			Cause:String::from("Obligation/Extension::Shared_Alias"),

			Retire:String::from(
				"derive the runtime requirement \
				 (node_modules/typescript/lib/tsserver.js) from the \
				 extension's own manifest/source and select the distribution \
				 by it",
			),

			Witness:String::from("Rest/Test/Extension::Runtime_Entry_Exists"),

			Evidence:String::from(
				"marker:extensions/node_modules/typescript/lib/tsserver.js",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Extensions.GitHub_Excluded"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Exclude/Family.rs",
			),

			Mechanism:String::from("exclude"),

			Cause:String::from(
				"Obligation/Extension::Shared_Dependency_Conflict",
			),

			Retire:String::from(
				"per-extension dependency resolution or per-extension \
				 bundling, as upstream does",
			),

			Witness:String::from(
				"Rest/Test/Extension::Excluded_Extensions_Have_No_Row",
			),

			Evidence:String::from("marker:exclude:github"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Manifest.Location_And_Staging"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Extension.rs",
			),

			Mechanism:String::from("rewrite"),

			Cause:String::from("Obligation/Extension::Location_Authority"),

			Retire:String::from(
				"scanner owns extension location; the manifest is a manifest \
				 cache only",
			),

			Witness:String::from(
				"Rest/Test/Extension::Manifest_Has_No_Staging_Path",
			),

			Evidence:String::from("marker:manifest:builtin"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Enablement.Mirror"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Rewrite/Enablement.rs",
			),

			Mechanism:String::from("mirror"),

			Cause:String::from("Obligation/Extension::Enablement_Owner"),

			Retire:String::from(
				"one extension-management owner for enablement state",
			),

			Witness:String::from("Rest/Test/Enablement::Single_Owner"),

			Evidence:String::from("marker:enablement-mirror"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Server.Builtin_Filter"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Server/Dependency.rs",
			),

			Mechanism:String::from("filter"),

			Cause:String::from("Obligation/Walker::Specifier_Classification"),

			Retire:String::from(
				"classify language/host builtins in the walker at collection",
			),

			Witness:String::from("Rest/Test/Server::No_Builtin_Placements"),

			Evidence:String::from("marker:builtin-filter"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
	]
}

/// Write the declared workaround rows into the store and report how many.
pub fn Fn(Store:&Path) -> Result<usize, String> {
	let Rows = Rows();

	let Count = Store::Workaround::Write_With(
		Store,
		&Rows,
		Rows.len(),
		0,
		"maintain:workaround",
		"workarounds",
	)?;

	Ok(Count)
}
