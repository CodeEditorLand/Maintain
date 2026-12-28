//! # Test::Oracle::Refuse::ANameDeclaredTwiceIsRefused: Assert a name declared twice is refused with a diagnostic naming the

/// Assert a name declared twice is refused with a diagnostic naming the
/// duplicate.
#[test]
fn Fn() {

	let Broken = format!(
		"{}\ninterface HoverShape {{ $again(): void; }}\n",

		crate::Config::Fixture::Const
	);

	match Oracle::Module::Parse::Fn(
		&Broken,

		"broken.ts",

		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a duplicated interface was accepted"),

		Err(Cause) => assert!(Cause.contains("declared twice"), "{}", Cause),
	}
}

use std::path::Path;

use LibraryMaintain::Oracle;
