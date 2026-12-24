//! # Test::GenerationEffect::Cases::Emit_Write_Builds_And_Applies_Write_Effect: `Codegen::Engine::Emit::Write` builds the `Write` effect, reports the changed answer and honors a dry run.

use LibraryMaintain::Codegen::Engine::Emit;

use crate::Support::Scratch::Struct as Scratch;

#[test]
fn Fn() {
	let Scratch = Scratch::New("emit-write");

	let At = Scratch.At("Out.json");

	let First = Emit::Write::Fn(&At, "{\"A\":1}", "Test", false, None)
		.expect("write");

	assert!(First.Changed);

	assert_eq!(First.Path, At);

	let Again = Emit::Write::Fn(&At, "{\"A\":1}", "Test", false, None)
		.expect("again");

	assert!(!Again.Changed, "the same bytes report unchanged");

	let Dry =
		Emit::Write::Fn(&At, "{\"A\":2}", "Test", true, None).expect("dry");

	assert!(Dry.Changed, "the dry run sees different bytes");

	assert_eq!(
		std::fs::read_to_string(&At).expect("read"),
		"{\"A\":1}",
		"a dry run leaves the file unchanged"
	);
}
