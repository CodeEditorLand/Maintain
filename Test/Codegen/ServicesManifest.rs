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
//! - `Render_Produces_Module`: `Codegen::Services::Render` produces the
//!   service-bag interfaces and the global `declare var` through the OXC
//!   TypeScript codegen path. `Codegen_DryRun_Unchanged` is the check-time gate
//!   that compares the committed `Services.d.ts` against that renderer output;
//!   the OXC formatting reconciliation is a `Maintain Codegen Services`
//!   regeneration follow-up.
//! - `TypeScript_Module_Renders_Typed_Declarations`: the TypeScript
//!   `Module`/`Declare` renderer emits a typed type alias, documented interface
//!   and `declare var` exactly, and `Machine::Run` round-trips an inline
//!   object/array row.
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

use LibraryMaintain::{Codegen::Services, Gate, Runtime::Root};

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

	assert_eq!(
		Manifest_Names.len(),
		Manifest.Interfaces.len(),
		"no duplicate rows"
	);

	assert_eq!(Declared_Names.len(), Declared.len(), "no duplicate interfaces");

	assert_eq!(
		Manifest_Names, Declared_Names,
		"manifest covers every interface"
	);

	let Bags:Vec<&Services::Row> =
		Manifest.Interfaces.iter().filter(|Each| Each.Kind == "Bag").collect();

	assert_eq!(Bags.len(), 1, "exactly one bag row");

	let Bag_Names:BTreeSet<&str> =
		Bags[0].BagKeys.iter().map(|Each| Each.Name.as_str()).collect();

	let Key_Names:BTreeSet<&str> =
		Keys.iter().map(|Each| Each.as_str()).collect();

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

	assert!(
		!Changed,
		"Services.d.ts is out of date; run Maintain Codegen Services"
	);
}

/// The OXC TypeScript renderer produces the service-bag declarations.
#[test]
fn Render_Produces_Module() {
	let (_Root, Manifest) = Load();

	let Rendered = Services::Render(&Manifest).expect("services render");

	assert!(
		Rendered.contains("interface CelServicesProbe"),
		"the bag interface is rendered"
	);

	assert!(
		Rendered.contains(
			"declare var __CEL_SERVICES__: CelServicesProbe | undefined;"
		),
		"the global declare var is rendered"
	);
}

/// The TypeScript module renderer emits every generated declaration class and
/// the inline row layouts round-trip through the machine.
#[test]
fn TypeScript_Module_Renders_Typed_Declarations() {
	use Syntactic::TypeScript::{
		Machine,
		Model::{Kind, Module, Patch, Section, Value},
	};

	let Declare = Machine::Declare("declare var __X__: string | undefined;")
		.expect("declare var parses");

	assert_eq!(Declare.Kind, Kind::Declare);

	let Sections = vec![
		Section::Text("// head\n\n".to_string()),
		Section::Declaration(Patch {
			Name:"Kind".to_string(),
			Value:Value::Union(vec![
				Value::String("A".to_string()),
				Value::String("B".to_string()),
			]),
			Kind:Kind::TypeAlias,
			Export:true,
			Doc:None,
			Type:None,
			Members:Vec::new(),
		}),
		Section::Declaration(Patch {
			Name:"Shape".to_string(),
			Value:Value::Raw(String::new()),
			Kind:Kind::Interface,
			Export:true,
			Doc:Some("/** Doc */".to_string()),
			Type:None,
			Members:vec!["\tvalue: string;".to_string()],
		}),
		Section::Declaration(Declare),
		Section::Text("\n".to_string()),
	];

	let Text = Machine::Module(&Module { Sections }).expect("module renders");

	assert_eq!(
		Text.contains("export type Kind = \"A\" | \"B\";"),
		true,
		"the union type alias is rendered: {Text}"
	);

	assert!(
		Text.contains("/** Doc */") && Text.contains("export interface Shape"),
		"the documented interface is rendered: {Text}"
	);

	assert!(
		Text.contains("declare var __X__: string | undefined;"),
		"the declare var is rendered: {Text}"
	);

	let Inline = Machine::Run(
		"export const Rows = [];\n",
		&[(
			"Rows".to_string(),
			Value::Array_Inline(vec![Value::InlineObject(vec![
				("A".to_string(), Value::String("x".to_string())),
				(
					"B".to_string(),
					Value::InlineArray(vec![Value::String("y".to_string())]),
				),
			])]),
		)],
	)
	.expect("inline rows round-trip");

	assert!(
		Inline.contains("\"x\"") && Inline.contains("\"y\""),
		"the inline rows are rendered: {Inline}"
	);
}
