//! # Test::TypeScriptValidation::Cases::Machine_Module_TypeChecks_Rendered_Module: `Machine::Entry::Module::Fn` refuses a typed declaration whose value does not satisfy its annotation.

#[test]
fn Fn() {
	let Bad = Module {
		Sections:vec![Section::Declaration(Patch {
			Name:"Bad".to_string(),

			Value:Value::String("not a number".to_string()),

			Kind:Kind::Const,

			Export:true,

			Doc:None,

			Type:Some("number".to_string()),

			Members:Vec::new(),
		})],
	};

	let Error = Run_Module(&Bad)
		.expect_err("the rendered module type mismatch is refused");

	assert!(
		Error.contains("TS2322"),
		"Machine::Entry::Module::Fn reports the tsrs diagnostic: {Error}"
	);

	let Good = Module {
		Sections:vec![Section::Declaration(Patch {
			Name:"Good".to_string(),

			Value:Value::Number(1.0),

			Kind:Kind::Const,

			Export:true,

			Doc:None,

			Type:Some("number".to_string()),

			Members:Vec::new(),
		})],
	};

	Run_Module(&Good).expect("a well-typed module renders");
}

use Syntactic::TypeScript::{
	Machine::Entry::Module::Fn as Run_Module,
	Model::{
		Declare::{Kind::Enum as Kind, Patch::Struct as Patch},
		Module::{Section::Enum as Section, Struct as Module},
		Value::Enum as Value,
	},
};
