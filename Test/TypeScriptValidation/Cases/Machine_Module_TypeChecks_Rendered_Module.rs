//! # Test::TypeScriptValidation::Cases::Machine_Module_TypeChecks_Rendered_Module: `Machine::Entry::Module::Fn` refuses a typed declaration whose value does not satisfy its annotation.

#[test]
fn Machine_Module_TypeChecks_Rendered_Module() {
	let Bad = New_Module(Module_Body {
		Sections: vec![Section::Declaration(New_Patch(Patch_Body {
			Name: "Bad".to_string(),

			Value: Value::String("not a number".to_string()),

			Kind: Kind::Const,

			Export: true,

			Doc: None,

			Type: Some("number".to_string()),

			Members: Vec::new(),
		}))],
	});

	let Error = Run_Module(&Bad)
		.expect_err("the rendered module type mismatch is refused");

	assert!(
		Error.contains("TS2322"),
		"Machine::Entry::Module::Fn reports the tsrs diagnostic: {Error}"
	);

	Run_Module(&New_Module(Module_Body {
		Sections: vec![Section::Declaration(New_Patch(Patch_Body {
			Name: "Good".to_string(),

			Value: Value::Number(1.0),

			Kind: Kind::Const,

			Export: true,

			Doc: None,

			Type: Some("number".to_string()),

			Members: Vec::new(),
		}))],
	}))
	.expect("a well-typed module renders");
}

use Syntactic::TypeScript::{
	Machine::Entry::Module::Fn as Run_Module,
	Model::{
		Declare::{
			Kind::DeclareKindEnum as Kind,
			Patch::{Body as Patch_Body, New as New_Patch},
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
