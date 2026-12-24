//! # Test::TypeScript::Cases::AsConst_Satisfies_Model_Round_Trips: An `as const satisfies` array round-trips through OXC, including a `readonly T[]` type tail.

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::{Type::Enum as Type, Value::Enum as Value},
};

use crate::Support::Row::Fn as Row;

#[test]
fn Fn() {
	let Source = "interface Row { Name: string }\n\nexport const Rows = [] as const satisfies readonly Row[];\n";

	let Patches = [(
		"Rows".to_string(),
		Value::Satisfies(
			Box::new(Value::AsConst(Box::new(Value::Array(vec![Row(
				"Name", "sky://a",
			)])))),
			Type::ReadonlyArray(Box::new(Type::Named("Row".to_string()))),
		),
	)];

	let Output = Run(Source, &Patches)
		.expect("the array as const satisfies round-trips");

	assert!(
		Output.contains("\"Name\": \"sky://a\""),
		"the row is rendered: {Output}"
	);

	assert!(
		Output.contains("] as const satisfies readonly Row[];"),
		"the readonly array tail is rendered: {Output}"
	);

	let Again =
		Run(&Output, &Patches).expect("the rendered value re-renders");

	assert_eq!(Output, Again, "model round-trip is byte-equal");
}
