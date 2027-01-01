//! # Test::TypeScript::Cases::Table_Render_Parse_Render_Is_Byte_Equal: `Generator::Codegen::Engine::Table::Render` renders through the TypeScript machine and re-rendering the produced text is byte-equal.

#[test]
fn Table_Render_Parse_Render_Is_Byte_Equal() {

	let Rows = vec![
		("AuthCreateSession".to_string(), "auth:createSession".to_string()),

		(
			"BrowserViewCloseDevTools".to_string(),

			"browserView:closeDevTools".to_string(),
		),
	];

	let First = Table::Render::Fn(
		"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

		&Rows,

		"Readonly<Record<string, string>>",
	)
	.expect("the table renders through the TypeScript machine");

	assert!(
		First.contains("export default {"),

		"the default export skeleton survives: {First}"
	);

	assert!(
		First.contains("\tAuthCreateSession: \"auth:createSession\","),

		"the row is rendered: {First}"
	);

	assert!(
		First
			.contains("} as const satisfies Readonly<Record<string, string>>;"),

		"the satisfies tail is rendered: {First}"
	);

	let Patches = [(
		"default".to_string(),

		Value::Satisfies(
			Box::new(Value::AsConst(Box::new(Value::Object_Spaced(vec![
				(
					"AuthCreateSession".to_string(),

					Value::String("auth:createSession".to_string()),
				),

				(
					"BrowserViewCloseDevTools".to_string(),

					Value::String("browserView:closeDevTools".to_string()),
				),
			])))),

			Type::Named("Readonly<Record<string, string>>".to_string()),
		),
	)];

	let Second = Run(&First, &Patches).expect("the rendered table re-renders");

	assert_eq!(First, Second, "render -> parse -> render is byte-equal");

	Table::Validate::Fn("Test", &First).expect("the rendered table validates");
}

use ::Generator::Codegen::Engine::Table;

use Syntactic::TypeScript::{
	Machine::Entry::Run::Fn as Run,
	Model::{Type::TypeScriptModelEnum as Type, Value::ModelValueEnum as Value},
};
