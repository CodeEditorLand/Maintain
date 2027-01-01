//! # Test::TypeScript::Cases::Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit: The generic artifact machine drives a kind through the lifecycle and returns a write effect.

#[test]
fn Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit() {

	let mut Each = Artifact::Machine::ArtifactMachine::New(Echo, "");

	Each.Plan(&"Out.ts".to_string()).expect("plan");

	Each.Model().expect("model");

	Each.Render().expect("render");

	Each.Verify().expect("verify");

	assert!(Each.Changed, "the rendered text differs from the current");

	match Each.Commit(false).expect("commit") {
		Effect::GenerationEffect::Write { Path, .. } => {
			assert_eq!(Path, "Out.ts");
		},

		_ => panic!("a changed non-dry run commits a Write effect"),
	}

	Each.Verify_Write().expect("verified");

	assert_eq!(Each.State, "Verified");

	use Store::Build::Generation::{Artifact, Effect};
}

use crate::Support::Echo::SupportEchoRowType as Echo;
