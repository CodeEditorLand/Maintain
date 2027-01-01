//! # Test::GenerationEffect::Cases::Write_Effect_Repairs_Tampered_Output_Through_Skip_Cache: A write whose on-disk output was altered after the skip cache recorded it is a miss that restores the formed bytes; a clean rerun and a dry run report unchanged.

#[test]
fn Write_Effect_Repairs_Tampered_Output_Through_Skip_Cache() {

	let Scratch = Scratch::New("skip-cache-repair");

	let At = Scratch.At("Out.json");

	let Effect = crate::Support::Write_At::Fn(&At, b"{\"A\":1}");

	assert!(
		Emit::Apply::Fn(&Effect, false, None).expect("write").Changed,

		"the first write records the output digest"
	);

	assert!(
		!Emit::Apply::Fn(&Effect, false, None).expect("unchanged").Changed,

		"the recorded input and output digests hit"
	);

	std::fs::write(&At, b"{\"A\":2}").expect("tamper");

	assert!(
		Emit::Apply::Fn(&Effect, true, None).expect("dry tampered").Changed,

		"a dry run sees the altered output digest as changed"
	);

	assert_eq!(
		std::fs::read(&At).expect("read"),

		b"{\"A\":2}".to_vec(),

		"a dry run leaves the tampered output untouched"
	);

	assert!(
		Emit::Apply::Fn(&Effect, false, None).expect("repair").Changed,

		"an altered output digest is a miss that rewrites the formed bytes"
	);

	assert_eq!(
		std::fs::read(&At).expect("read"),

		b"{\"A\":1}".to_vec(),

		"the formed bytes replace the tampered output"
	);

	assert!(
		!Emit::Apply::Fn(&Effect, true, None).expect("dry current").Changed,

		"a dry run of a current output reports unchanged"
	);
}

use ::Generator::Codegen::Engine::Emit;

use crate::Support::Scratch::SupportScratch as Scratch;
