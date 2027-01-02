//! # Format::Tests::Context::Dispatch::Claims_Known_Extensions_And_Refuses_Unknown: Assert each claimed extension maps to one pass and an unclaimed extension maps to none.

/// Assert each claimed extension maps to its one pass regardless of case, and
/// an unclaimed or missing extension maps to none.
#[test]
fn Claims_Known_Extensions_And_Refuses_Unknown() {
	let Pass = crate::Context::Dispatch::Fn;

	assert_eq!(
		Pass(Path::new("Script.sh")),
		Some(crate::Kind::FormatKindEnum::Shell)
	);

	assert_eq!(
		Pass(Path::new("Script.BASH")),
		Some(crate::Kind::FormatKindEnum::Shell),
		"the extension match ignores case"
	);

	assert_eq!(
		Pass(Path::new("Source/Main.rs")),
		Some(crate::Kind::FormatKindEnum::Rust)
	);

	assert_eq!(
		Pass(Path::new("Source/Main.RS")),
		Some(crate::Kind::FormatKindEnum::Rust),
		"the extension match ignores case"
	);

	assert_eq!(
		Pass(Path::new("Source/App.tsx")),
		Some(crate::Kind::FormatKindEnum::Prettier)
	);

	assert_eq!(
		Pass(Path::new("Source/Config.jsonc")),
		Some(crate::Kind::FormatKindEnum::Prettier)
	);

	assert_eq!(
		Pass(Path::new("Source/Readme.md")),
		Some(crate::Kind::FormatKindEnum::Prettier)
	);

	assert_eq!(
		Pass(Path::new("Source/Prose.markdown")),
		Some(crate::Kind::FormatKindEnum::Prettier)
	);

	assert_eq!(
		Pass(Path::new("Source/Tool.py")),
		Some(crate::Kind::FormatKindEnum::Python)
	);

	assert_eq!(
		Pass(Path::new("Source/Notes.txt")),
		None,
		"an unclaimed extension has no default pass"
	);

	assert_eq!(
		Pass(Path::new("Source/Archive.rs.bak")),
		None,
		"only the last extension decides"
	);

	assert_eq!(
		Pass(Path::new("Source/README")),
		None,
		"a file with no extension has no pass"
	);
}

use std::path::Path;
