//! # Test::GenerationEffect::Cases::Artifact_Machine_Commit_Applies_Write_Then_Record: The generic `Artifact::Machine` commit effect applies through the same interpreter, writing once and recording an unchanged receipt on the next run.

use LibraryMaintain::Codegen::Engine::Emit;
use Store::{
	Build::Generation::Artifact,
	Workflow::Receipt,
};

use crate::Support::Echo::Struct as Echo;
use crate::Support::Scratch::Struct as Scratch;

#[test]
fn Fn() {
	let Scratch = Scratch::New("machine");

	let At = Scratch.At("Out.txt");

	let Store = Scratch.Store();

	let Target = At.display().to_string();

	let mut Each = Artifact::Machine::Struct::New(Echo, "");

	Each.Plan(&Target).expect("plan");

	Each.Model().expect("model");

	Each.Render().expect("render");

	Each.Verify().expect("verify");

	let Intent = Each.Commit(false).expect("commit");

	let Outcome =
		Emit::Apply::Fn(&Intent, false, Some(&Store)).expect("apply write");

	assert!(Outcome.Changed, "the first run writes the artifact");

	Each.Verify_Write().expect("verified");

	let Current = std::fs::read_to_string(&At).expect("read");

	let mut Again = Artifact::Machine::Struct::New(Echo, &Current);

	Again.Plan(&Target).expect("plan");

	Again.Model().expect("model");

	Again.Render().expect("render");

	Again.Verify().expect("verify");

	assert!(!Again.Changed, "the second run renders the same text");

	let Intent = Again.Commit(false).expect("commit unchanged");

	let Outcome =
		Emit::Apply::Fn(&Intent, false, Some(&Store)).expect("apply record");

	assert!(Outcome.Receipt.is_some(), "an unchanged run records its receipt");

	let Rows = Receipt::Read(&Store).expect("receipts");

	assert_eq!(Rows.len(), 1);
}
