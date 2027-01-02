//! # Contract::Tests::Render::Invariants_Report_Errors: schema and check invariant failures are reported

/// Schema and check invariant failures are reported.
#[test]
fn Invariants_Report_Errors() {
	let Output = Sample_Output::Fn();

	assert!(Render::Invariants(&Output).iter().all(|Each| Each.Ok));

	let mut Broken = Output;

	Broken.Schema = String::from("Wrong/1");

	Broken.Checks.push(::Generator::Validate::CheckRow {
		Check:String::from("Broken"),

		Detail:String::from("deliberate"),

		Level:String::from("error"),
	});

	let Invariants = Render::Invariants(&Broken);

	assert!(Invariants.iter().any(|Each| Each.ID == "Schema" && !Each.Ok));

	assert!(Invariants.iter().any(|Each| Each.ID == "Checks" && !Each.Ok));
}

use crate::Contract::Render;

use crate::Contract::Tests::Support::Sample_Output;
