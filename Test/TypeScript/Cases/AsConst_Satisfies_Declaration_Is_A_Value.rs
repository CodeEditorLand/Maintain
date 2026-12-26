//! # Test::TypeScript::Cases::AsConst_Satisfies_Declaration_Is_A_Value: A declaration whose initialiser is `[] as const satisfies ...` is classified as a value and can be patched.

#[test]
fn Fn() {

	let mut Each =
		Struct::Read(
			"interface Row { Name: string }\n\nexport const Rows = [] as const satisfies readonly Row[];\n",
		)
			.expect("reads");

	Each.Compose(
		"Rows",

		Value::Satisfies(
			Box::new(Value::AsConst(Box::new(Value::Array(vec![Row(
				"Name", "sky://a",
			)])))),

			Type::ReadonlyArray(Box::new(Type::Named("Row".to_string()))),
		),
	)
	.expect("an array as const satisfies declaration is patchable");

	Each.Validate().expect("validates");

	Each.Render().expect("renders");
}

use Syntactic::TypeScript::{
	Machine::Struct,
	Model::{Type::Enum as Type, Value::Enum as Value},
};

use crate::Support::Row::Fn as Row;
