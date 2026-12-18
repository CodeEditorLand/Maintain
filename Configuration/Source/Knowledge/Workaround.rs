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

use Store::{Obligation::Type as Obligation, Workaround::Type};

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
				"Element/Rest/Configuration/Source/Extension/Packages.rs:\
				 Extension::Catalog::Shared",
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

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Exclude/Family.rs:BuiltIn",
			),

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

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Extension.rs:Scan",
			),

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

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Rewrite/Enablement.rs",
			),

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

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Server/Dependency.rs",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
	]
}

/// The obligations the declared workaround causes name.
pub fn Obligations() -> Vec<Obligation> {
	vec![
		Obligation {
			Id:String::from("Extension::Shared_Alias"),

			Element:String::from("Rest"),

			Subject:String::from(
				"Extension::Catalog::Shared digests the pinned editor's \
				 typecheck alias (typescript -> npm:@typescript/typescript6) \
				 as the runtime tsserver",
			),

			Detail:String::from(
				"@typescript/typescript6 ships no lib/tsserver.js; the \
				 installed typescript@6.0.3 does. The runtime requirement \
				 must be derived from the extension's own manifest/source and \
				 the distribution selected by it.",
			),

			Gate:String::from("cargo test -p Rest --test Extension"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Extension::Shared_Dependency_Conflict"),

			Element:String::from("Rest"),

			Subject:String::from(
				"one shared extensions/node_modules for every built-in \
				 extension",
			),

			Detail:String::from(
				"one shared extensions/node_modules cannot carry \
				 @vscode/extension-telemetry@0.9 (git, markdown, typescript) \
				 and @1.0 (github) at once; per-extension dependency \
				 resolution or per-extension bundling is needed, as upstream \
				 does.",
			),

			Gate:String::from("cargo test -p Rest --test Extension"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Extension::Location_Authority"),

			Element:String::from("Rest"),

			Subject:String::from(
				"extensions.manifest.json doubles as location authority and \
				 records build-time staging paths",
			),

			Detail:String::from(
				"the scanner owns extension location; the manifest is a \
				 manifest cache only and must not carry the staging path or \
				 the builtin flag as location.",
			),

			Gate:String::from("cargo test -p Rest --test Extension"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Extension::Enablement_Owner"),

			Element:String::from("Rest"),

			Subject:String::from(
				"extensionsIdentifiers/disabled mirrored between the \
				 workbench (IndexedDB) and Mountain's memento",
			),

			Detail:String::from(
				"two owners for one fact: the workbench keeps enablement in \
				 IndexedDB, Mountain keeps a copy in its memento, mirrored \
				 over MountainIPCInvoke(\"extensions:setDisabled\"). One \
				 extension-management owner is needed.",
			),

			Gate:String::from("cargo test -p Rest --test Model"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Walker::Specifier_Classification"),

			Element:String::from("Rest"),

			Subject:String::from(
				"the node-server dependency walker treats every bare \
				 specifier as an npm package",
			),

			Detail:String::from(
				"language/host builtins (fs, path, crypto, electron, ...) are \
				 classified by a filter after collection; the walker must \
				 classify them at collection.",
			),

			Gate:String::from("cargo test -p Rest --test Server"),

			Status:String::from("Open"),
		},
	]
}

/// Write the declared workaround rows and their obligation causes into the
/// store and report how many of each were written.
pub fn Fn(Store:&Path) -> Result<(usize, usize), String> {
	let Rows = Rows();

	let Causes = Obligations();

	let Obligation_Count = Store::Obligation::Write(Store, &Causes)?;

	let Count = Store::Workaround::Write_With(
		Store,
		&Rows,
		Rows.len(),
		0,
		"maintain:workaround",
		"workarounds",
	)?;

	Ok((Count, Obligation_Count))
}
