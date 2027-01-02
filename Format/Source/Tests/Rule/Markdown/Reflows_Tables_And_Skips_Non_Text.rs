//! # Format::Tests::Rule::Markdown::Reflows_Tables_And_Skips_Non_Text: Assert the Markdown rule reflows tables once, leaves prose unchanged and skips non-text files.

/// Assert a table is rewritten to the shared formatter output once, prose with
/// no table is unchanged and a file that is not UTF-8 is skipped.
#[test]
fn Reflows_Tables_And_Skips_Non_Text() {
	let Root = std::env::temp_dir()
		.join(format!("Maintain-Format-Tests-Markdown-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root)
		.expect("the temporary fixture directory is created");

	let Target = |Name: &str| {
		crate::Target::Struct {
			Path: Root.join(Name),

			Kind: crate::Kind::FormatKindEnum::Markdown,
		}
	};

	let Table = Root.join("Table.md");

	let Original = "| A | B |\n| --- | --- |\n| x | longer |\n";

	std::fs::write(&Table, Original).expect("the table fixture is written");

	let Expected = Hosted::Markdown::Table::Format::Fn(Original);

	assert_ne!(Expected, Original, "the fixture table has columns to pad");

	let Changed = crate::Rule::Markdown::Fn(&Target("Table.md"))
		.expect("the table file is read");

	assert!(Changed.Changed && !Changed.Skipped);

	assert_eq!(
		std::fs::read_to_string(&Table).expect("the rewritten table is read"),
		Expected
	);

	let Again = crate::Rule::Markdown::Fn(&Target("Table.md"))
		.expect("the normalised table is read again");

	assert!(
		!Again.Changed && !Again.Skipped,
		"a normalised table is unchanged"
	);

	let Prose = Root.join("Prose.md");

	let Text = "# Title\n\nA paragraph.\n";

	std::fs::write(&Prose, Text).expect("the prose fixture is written");

	let Unchanged = crate::Rule::Markdown::Fn(&Target("Prose.md"))
		.expect("the prose file is read");

	assert!(
		!Unchanged.Changed && !Unchanged.Skipped,
		"prose with no table is unchanged"
	);

	assert_eq!(
		std::fs::read_to_string(&Prose).expect("the prose file is read"),
		Text
	);

	let Binary = Root.join("Binary.md");

	let Bytes = vec![0xFFu8, 0xFE];

	std::fs::write(&Binary, &Bytes).expect("the non-text fixture is written");

	let Skipped = crate::Rule::Markdown::Fn(&Target("Binary.md"))
		.expect("the non-text file is classified");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a Markdown file that is not UTF-8 is skipped"
	);

	assert_eq!(
		std::fs::read(&Binary).expect("the non-text fixture is read"),
		Bytes
	);

	let _ = std::fs::remove_dir_all(&Root);
}
