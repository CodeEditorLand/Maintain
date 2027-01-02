//! # Test::Codegen::ServicesManifest::Render::TypeScript_Module_Renders_Typed_Declarations: the TypeScript module renderer emits every generated declaration class and the inline row layouts round-trip through the machine

/// The TypeScript module renderer emits every generated declaration class and
/// the inline row layouts round-trip through the machine.
#[test]
fn TypeScript_Module_Renders_Typed_Declarations() {
	let Declare =
		Machine::Entry::Declare::Fn("declare var __X__: string | undefined;")
			.expect("declare var parses");

	assert_eq!(Declare.Body.Kind, Kind::Declare);

	let Text = Machine::Entry::Module::Fn(&New_Module(Module_Body {
		Sections: vec![
			Section::Text("// head\n\n".to_string()),
			Section::Declaration(New_Patch(Patch_Body {
				Name: "Kind".to_string(),
				Value: Value::Union(vec![
					Value::String("A".to_string()),
					Value::String("B".to_string()),
				]),
				Kind: Kind::TypeAlias,
				Export: true,
				Doc: None,
				Type: None,
				Members: Vec::new(),
			})),
			Section::Declaration(New_Patch(Patch_Body {
				Name: "Shape".to_string(),
				Value: Value::Raw(String::new()),
				Kind: Kind::Interface,
				Export: true,
				Doc: Some("/** Doc */".to_string()),
				Type: None,
				Members: vec!["\tvalue: string;".to_string()],
			})),
			Section::Declaration(Declare),
			Section::Text("\n".to_string()),
		],
	}))
	.expect("module renders");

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

	let Inline = Machine::Entry::Run::Fn(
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

	use Syntactic::TypeScript::{
		Machine,
		Model::{
			Declare::{
				Kind::DeclareKindEnum as Kind,
				Patch::{
					Body as Patch_Body,
					DeclarePatch as Patch,
					New as New_Patch,
				},
			},
			Module::{
				Body as Module_Body,
				ModelModule as Module,
				New as New_Module,
				Section::ModuleSection as Section,
			},
			Value::ModelValueEnum as Value,
		},
	};
}

use LibraryMaintain::Gate;
