//! # Test::GenerationEffect::Cases::Write_Effect_Dry_Run_Compares_Without_Writing: A dry-run `Write` reports whether the bytes differ without creating the file.

#[test]
fn Write_Effect_Dry_Run_Compares_Without_Writing() {
	let Scratch = Scratch::New("dry-write");

	let At = Scratch.At("Out.json");

	let Effect = Write_At(&At, b"{\"A\":1}");

	assert!(
		Emit::Apply::Fn(&Effect, true, None).expect("dry").Changed,
		"the missing file differs"
	);

	assert!(!At.exists(), "a dry run must not create the file");

	assert!(Emit::Apply::Fn(&Effect, false, None).expect("write").Changed);

	assert!(
		!Emit::Apply::Fn(&Effect, true, None).expect("dry again").Changed,
		"the bytes now match"
	);

	let Empty = Scratch.At("Empty.json");

	assert!(
		Emit::Apply::Fn(&Write_At(&Empty, b""), true, None)
			.expect("dry empty")
			.Changed,
		"a missing empty file would still be created"
	);

	assert!(!Empty.exists(), "the empty dry run does not create the file");
}

use ::Generator::Codegen::Engine::Emit;

use crate::Support::{
	Scratch::SupportScratch as Scratch,
	Write_At::Fn as Write_At,
};
