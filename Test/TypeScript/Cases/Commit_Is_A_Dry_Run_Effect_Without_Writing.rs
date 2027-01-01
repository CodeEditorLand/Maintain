//! # Test::TypeScript::Cases::Commit_Is_A_Dry_Run_Effect_Without_Writing: A dry-run commit reports the changed bytes without writing.

#[test]
fn Commit_Is_A_Dry_Run_Effect_Without_Writing() {
	let mut Each =
		TypeScriptMachine::Read("export const A = 1;\n").expect("reads");

	Each.Compose("A", Value::Number(2.0)).expect("compose");

	Each.Validate().expect("validate");

	Each.Render().expect("render");

	Each.Diff().expect("diff");

	let Commit = Each.Commit(true).expect("commit");

	assert!(Commit.Changed, "the value changed");

	assert!(!Commit.Write, "a dry run does not write");

	assert_eq!(Commit.Bytes, b"export const A = 2;\n".to_vec());

	assert_eq!(Each.State, State::Check);
}

use Syntactic::TypeScript::{
	Machine::{Contract::State::ContractStateEnum as State, TypeScriptMachine},
	Model::Value::ModelValueEnum as Value,
};
