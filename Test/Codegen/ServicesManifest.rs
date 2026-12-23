//! # LibraryMaintain::Test::Codegen::ServicesManifest: Services manifest coverage and parity
//!
//! ## Contract
//!
//! - `Manifest_Covers_Declarations`: the authored
//!   `Element/Sky/Model/Services.json` has one row for every interface in the
//!   committed `Services.d.ts` and vice versa, one `Bag` row whose keys are
//!   exactly the `CelServicesProbe` keys, and the two derived rows
//!   `CelQuickDiffRegistration` and `ShowMessageRequest`.
//! - `Manifest_Facts_Resolve`: every interface/bag fact row resolves by ID,
//!   module, line and `SourceSha256` and every `FactMember` exists in its
//!   upstream schema.
//! - `Parity_Gate_Passes`: `Gate::Services_Parity` accepts the committed pair.
//! - `Codegen_DryRun_Unchanged`: `Codegen::Services::Fn(root, true)` reports no
//!   change, so the committed `Services.d.ts` equals the generator output.
//! - `MUST` fail on any missing, extra, duplicate or unresolved row (mechanism:
//!   equality assertions and `expect`).
//!
//! ## Limits
//!
//! - Reads the committed tree; it does not write or regenerate any file.
//! - Static source/fact inspection only; it does not compile the generated
//!   TypeScript beyond the generator's own parser check.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::collections::BTreeSet;

use LibraryMaintain::Codegen::Services;
use LibraryMaintain::Gate;
use LibraryMaintain::Runtime::Root;

/// Resolve the Land root and read the authored manifest.
fn Load() -> (std::path::PathBuf, Services::Manifest) {
	let Root = Root::Fn().expect("land root");

	let Manifest = Services::Read(&Root).expect("services manifest");

	(Root, Manifest)
}

/// The manifest rows and the committed declarations name the same interfaces
/// and bag keys exactly once.
#[test]
fn Manifest_Covers_Declarations() {
	let (Root, Manifest) = Load();

	let Text = std::fs::read_to_string(Root.join(&Manifest.Source))
		.expect("Services.d.ts");

	let Declared = Services::Interfaces(&Text);

	let Keys = Services::Bag_Keys(&Text);

	assert_eq!(Declared.len(), 48, "Services.d.ts declares 48 interfaces");

	assert_eq!(
		Manifest.Interfaces.len(),
		Declared.len(),
		"manifest rows equal declared interfaces"
	);

	let Manifest_Names:BTreeSet<&str> =
		Manifest.Interfaces.iter().map(|Each| Each.Name.as_str()).collect();

	let Declared_Names:BTreeSet<&str> =
		Declared.iter().map(|Each| Each.as_str()).collect();

	assert_eq!(Manifest_Names.len(), Manifest.Interfaces.len(), "no duplicate rows");

	assert_eq!(Declared_Names.len(), Declared.len(), "no duplicate interfaces");

	assert_eq!(Manifest_Names, Declared_Names, "manifest covers every interface");

	let Bags:Vec<&Services::Row> = Manifest
		.Interfaces
		.iter()
		.filter(|Each| Each.Kind == "Bag")
		.collect();

	assert_eq!(Bags.len(), 1, "exactly one bag row");

	let Bag_Names:BTreeSet<&str> =
		Bags[0].BagKeys.iter().map(|Each| Each.Name.as_str()).collect();

	let Key_Names:BTreeSet<&str> = Keys.iter().map(|Each| Each.as_str()).collect();

	assert_eq!(Bag_Names.len(), Bags[0].BagKeys.len(), "no duplicate bag keys");

	assert_eq!(Key_Names.len(), Keys.len(), "no duplicate declared keys");

	assert_eq!(Bag_Names, Key_Names, "bag keys cover every declared key");

	let Derived:BTreeSet<&str> = Manifest
		.Interfaces
		.iter()
		.filter(|Each| Each.Kind == "Derived")
		.map(|Each| Each.Name.as_str())
		.collect();

	assert_eq!(
		Derived,
		BTreeSet::from(["CelQuickDiffRegistration", "ShowMessageRequest"]),
		"derived rows"
	);
}

/// Every fact reference resolves and every fact member exists upstream.
#[test]
fn Manifest_Facts_Resolve() {
	let (Root, Manifest) = Load();

	let (Services_Rows, Schemas) = Services::Facts(&Root).expect("fact rows");

	assert!(!Services_Rows.is_empty(), "services fact tree is non-empty");

	assert!(!Schemas.is_empty(), "schemas fact tree is non-empty");

	Services::Validate(&Manifest, &Services_Rows, &Schemas)
		.expect("manifest facts resolve");
}

/// The parity gate accepts the committed manifest and generated file.
#[test]
fn Parity_Gate_Passes() {
	Gate::Services_Parity().expect("Services_Parity passes");
}

/// The committed Services declarations equal the generator output.
#[test]
fn Codegen_DryRun_Unchanged() {
	let (Root, _) = Load();

	let Changed = Services::Fn(&Root, true).expect("services dry run");

	assert!(!Changed, "Services.d.ts is out of date; run Maintain Codegen Services");
}
