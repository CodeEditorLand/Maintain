//! # Test::TypeScriptValidation::Cases::Machine_Render_Skips_Type_Check: `Machine::Entry::Render::Fn` and `Machine::Entry::Render_Module::Fn` render without the tsrs gate, so the shared write stage is the one gate for generator outputs.

#[test]
fn Fn() {
	let Rendered = Machine::Entry::Render::Fn(
		"export const Value: number = 1;\n",
		&[("Value".to_string(), Value::String("not a number".to_string()))],
	)
	.expect("the render-only entry does not type-check");

	assert!(
		Rendered.contains("not a number"),
		"the rendered patch is returned: {Rendered}"
	);

	let Rendered_Module = Machine::Entry::Render_Module::Fn(&Module {
		Sections:vec![Section::Declaration(Patch {
			Name:"Bad".to_string(),
			Value:Value::String("not a number".to_string()),
			Kind:Kind::Const,
			Export:true,
			Doc:None,
			Type:Some("number".to_string()),
			Members:Vec::new(),
		})],
	})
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
		Declare::{Kind::Enum as Kind, Patch::Struct as Patch},
		Module::{Section::Enum as Section, Struct as Module},
		Value::Enum as Value,
	},
};
