//! # Format::Tests::Rule::Blank::TypeScript_Refuses_Extensions_It_Does_Not_Own: Assert the TypeScript blank rule answers none for an extension it does not own.

/// Assert the TypeScript blank rule reports no outcome without reading a file
/// whose extension is not `ts`, `tsx`, `js` or `jsx`.
#[test]
fn TypeScript_Refuses_Extensions_It_Does_Not_Own() {
	for Name in ["Data.json", "Readme.md", "Style.css", "Config.toml"] {
		let Target = crate::Target::Struct {
			Path: Path::new("Source").join(Name),

			Kind: crate::Kind::FormatKindEnum::Prettier,
		};

		let Done = crate::Rule::Blank::TypeScript::Fn(&Target)
			.expect("an unowned extension is answered without a read");

		assert!(
			Done.is_none(),
			"{Name} is not owned by the TypeScript blank rule"
		);
	}
}

use std::path::Path;
