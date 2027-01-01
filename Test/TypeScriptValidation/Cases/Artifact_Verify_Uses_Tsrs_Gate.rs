//! # Test::TypeScriptValidation::Cases::Artifact_Verify_Uses_Tsrs_Gate: The Store `Artifact::Machine` Verify state fails a TypeScript artifact through the same tsrs gate.

#[test]
fn Artifact_Verify_Uses_Tsrs_Gate() {

	let At = "Element/Generated/ArtifactCheck.ts".to_string();

	let mut Valid = Artifact::Machine::ArtifactMachine::New(Checked, "");

	Valid
		.Plan(&(At.clone(), "export const Value: number = 1;\n".to_string()))
		.expect("plan");

	Valid.Model().expect("model");

	Valid.Render().expect("render");

	Valid.Verify().expect("well-typed artifact verifies");

	let mut Invalid = Artifact::Machine::ArtifactMachine::New(Checked, "");

	Invalid
		.Plan(&(
			At,

			"export const Value: number = \"not a number\";\n".to_string(),
		))
		.expect("plan");

	Invalid.Model().expect("model");

	Invalid.Render().expect("render");

	let Error = Invalid
		.Verify()
		.expect_err("the artifact Verify state refuses a tsrs error");

	assert!(
		Error.contains("TS2322"),

		"the artifact gate reports the tsrs diagnostic: {Error}"
	);
}

use Store::Build::Generation::Artifact;

use crate::Support::Checked::SupportChecked as Checked;
