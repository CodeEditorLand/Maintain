//! # Test::GenerationEffect::Cases::Artifact_Machine_Commit_Applies_Write_Then_Record: The generic `Artifact::Machine` commit effect applies through the same interpreter, writing once and recording an unchanged receipt on the next run.

#[test]
fn Artifact_Machine_Commit_Applies_Write_Then_Record() {

	let Scratch = Scratch::New("machine");

	let At = Scratch.At("Out.txt");

	let Store = Scratch.Store();

	let Target = At.display().to_string();

	let mut Each = Artifact::Machine::ArtifactMachine::New(Echo, "");

	Each.Plan(&Target).expect("plan");

	Each.Model().expect("model");

	Each.Render().expect("render");

	Each.Verify().expect("verify");

	assert!(
		Emit::Apply::Fn(
			&Each.Commit(false).expect("commit"),

			false,

			Some(&Store)
		)
		.expect("apply write")
		.Changed,

		"the first run writes the artifact"
	);

	Each.Verify_Write().expect("verified");

	let Current = std::fs::read_to_string(&At).expect("read");

	let mut Again = Artifact::Machine::ArtifactMachine::New(Echo, &Current);

	Again.Plan(&Target).expect("plan");

	Again.Model().expect("model");

	Again.Render().expect("render");

	Again.Verify().expect("verify");

	assert!(!Again.Changed, "the second run renders the same text");

	assert!(
		Emit::Apply::Fn(
			&Again.Commit(false).expect("commit unchanged"),

			false,

			Some(&Store)
		)
		.expect("apply record")
		.Receipt
		.is_some(),

		"an unchanged run records its receipt"
	);

	assert_eq!(Receipt::Read(&Store).expect("receipts").len(), 1);
}

use ::Generator::Codegen::Engine::Emit;

use Store::{Build::Generation::Artifact, Workflow::Receipt};

use crate::Support::{Echo::SupportEchoRow as Echo, Scratch::SupportScratch as Scratch};
