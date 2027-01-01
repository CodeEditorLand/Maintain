//! # Test::GenerationEffect::Cases::Delete_Effect_Removes_File_And_Dry_Run_Keeps_It: A dry-run `Delete` reports whether the file exists and keeps it; a real `Delete` removes it and a second delete reports `Changed:false`.

#[test]
fn Delete_Effect_Removes_File_And_Dry_Run_Keeps_It() {

	let Scratch = Scratch::New("delete");

	let At = Scratch.At("Out.txt");

	std::fs::write(&At, "x").expect("seed");

	let Effect = Effect::GenerationEffect::Delete { Path:At.display().to_string() };

	let Dry = Emit::Apply::Fn(&Effect, true, None).expect("dry delete");

	assert_eq!(Dry.Effect, "Delete");

	assert!(Dry.Changed, "the file exists");

	assert!(At.exists(), "a dry run must not delete the file");

	assert!(Emit::Apply::Fn(&Effect, false, None).expect("delete").Changed);

	assert!(!At.exists(), "the real delete removes the file");

	assert!(
		!Emit::Apply::Fn(&Effect, false, None).expect("delete again").Changed,

		"a missing file reports unchanged"
	);
}

use ::Generator::Codegen::Engine::Emit;

use Store::Build::Generation::Effect;

use crate::Support::Scratch::SupportScratch as Scratch;
