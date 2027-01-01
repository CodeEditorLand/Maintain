//! # Test::GenerationEffect::Cases::Write_Effect_Compares_Bytes_Exactly: A passthrough extension writes and compares the exact bytes; a changed byte reports `Changed:true`.

#[test]
fn Write_Effect_Compares_Bytes_Exactly() {
	let Scratch = Scratch::New("bytes");

	let At = Scratch.At("Out.json");

	assert!(
		Emit::Apply::Fn(&Write_At(&At, b"{\"A\":1}"), false, None)
			.expect("first")
			.Changed
	);

	assert_eq!(std::fs::read(&At).expect("read"), b"{\"A\":1}".to_vec());

	assert!(
		!Emit::Apply::Fn(&Write_At(&At, b"{\"A\":1}"), false, None)
			.expect("same")
			.Changed,
		"identical bytes report unchanged"
	);

	assert!(
		Emit::Apply::Fn(&Write_At(&At, b"{\"A\":2}"), false, None)
			.expect("different")
			.Changed
	);

	assert_eq!(std::fs::read(&At).expect("read"), b"{\"A\":2}".to_vec());
}

use ::Generator::Codegen::Engine::Emit;

use crate::Support::{
	Scratch::SupportScratch as Scratch,
	Write_At::Fn as Write_At,
};
