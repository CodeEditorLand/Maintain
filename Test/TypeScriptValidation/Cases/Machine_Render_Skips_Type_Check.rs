//! # Test::TypeScriptValidation::Cases::Machine_Render_Skips_Type_Check: `Machine::Entry::Render::Fn` and `Machine::Entry::Render_Module::Fn` render without the tsrs gate, so the shared write stage is the one gate for generator outputs.

#[test]
fn Machine_Render_Skips_Type_Check() {
	let Rendered = Machine::Entry::Render::Fn(
		"export const Value: number = 1;\n",
		&[("Value".to_string(), Value::String("not a number".to_string()))],
	)
	.expect("the render-only entry does not type-check");

	assert!(
		Rendered.contains("not a number"),
		"the rendered patch is returned: {Rendered}"
	);

	let Rendered_Module =
		Machine::Entry::Render_Module::Fn(&New_Module(Module_Body {
			Sections: vec![Section::Declaration(New_Patch(Patch_Body {
				Name: "Bad".to_string(),
				Value: Value::String("not a number".to_string()),
				Kind: Kind::Const,
				Export: true,
				Doc: None,
				Type: Some("number".to_string()),
				Members: Vec::new(),
			}))],
		}))
		.expect("the render-only module entry does not type-check");

	assert!(
		Rendered_Module.contains("Bad")
			&& Rendered_Module.contains("not a number"),
		"the rendered module is returned: {Rendered_Module}"
	);
}

use Syntactic::TypeScript::{
	Machine,
	Model::{
		Declare::{
			Kind::DeclareKindEnum as Kind,
			Patch::{Body as Patch_Body, New as New_Patch},
		},
		Module::{
			Body as Module_Body,
			New as New_Module,
			Section::ModuleSection as Section,
		},
		Value::ModelValueEnum as Value,
	},
};
