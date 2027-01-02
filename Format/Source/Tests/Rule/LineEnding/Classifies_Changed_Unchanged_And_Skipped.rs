//! # Format::Tests::Rule::LineEnding::Classifies_Changed_Unchanged_And_Skipped: Assert the line-ending rule normalises text and skips binary or non-text files.

/// Assert CRLF and a missing final newline are rewritten once, the normalised
/// file is then unchanged, a NUL in the inspected head or bytes that are not
/// UTF-8 are skipped, and a NUL past the head does not make a file binary.
#[test]
fn Classifies_Changed_Unchanged_And_Skipped() {
	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Tests-LineEnding-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root)
		.expect("the temporary fixture directory is created");

	let Target = |Name: &str| {
		crate::Target::Struct {
			Path: Root.join(Name),

			Kind: crate::Kind::FormatKindEnum::Dos2Unix,
		}
	};

	let Text = Root.join("Text.txt");

	std::fs::write(&Text, b"first\r\nsecond")
		.expect("the fixture file is written");

	let First = crate::Rule::LineEnding::Fn(&Target("Text.txt"))
		.expect("the line-ending rule reads the file");

	assert!(First.Changed, "CRLF and a missing final newline are rewritten");

	assert!(!First.Skipped);

	assert_eq!(First.Kind, crate::Kind::FormatKindEnum::Dos2Unix);

	assert_eq!(First.Path, Text);

	assert_eq!(
		std::fs::read(&Text).expect("the rewritten file is read"),
		b"first\nsecond\n".to_vec()
	);

	let Second = crate::Rule::LineEnding::Fn(&Target("Text.txt"))
		.expect("the normalised file is read again");

	assert!(
		!Second.Changed && !Second.Skipped,
		"a normalised file is unchanged"
	);

	assert_eq!(
		std::fs::read(&Text).expect("the normalised file is read"),
		b"first\nsecond\n".to_vec()
	);

	let Binary = Root.join("Binary.bin");

	std::fs::write(&Binary, b"bin\0ary\r\n")
		.expect("the binary fixture is written");

	let Skipped = crate::Rule::LineEnding::Fn(&Target("Binary.bin"))
		.expect("the binary file is classified");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a NUL byte in the inspected head skips the file"
	);

	assert_eq!(
		std::fs::read(&Binary).expect("the binary fixture is read"),
		b"bin\0ary\r\n".to_vec()
	);

	let Invalid = Root.join("Invalid.txt");

	let Bytes = vec![0xFFu8, 0xFE, b'\r', b'\n'];

	std::fs::write(&Invalid, &Bytes).expect("the non-text fixture is written");

	let Skipped = crate::Rule::LineEnding::Fn(&Target("Invalid.txt"))
		.expect("the non-text file is classified");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a file that is not UTF-8 is skipped"
	);

	assert_eq!(
		std::fs::read(&Invalid).expect("the non-text fixture is read"),
		Bytes
	);

	let Span: usize = 8000;

	let Deep = Root.join("Deep.txt");

	let mut Deep_Bytes = vec![b'a'; Span];

	Deep_Bytes.extend_from_slice(b"\0\r\n");

	std::fs::write(&Deep, &Deep_Bytes).expect("the deep fixture is written");

	let Changed = crate::Rule::LineEnding::Fn(&Target("Deep.txt"))
		.expect("the deep file is normalised");

	assert!(
		Changed.Changed,
		"a NUL past the inspected head is not binary and its CRLF is normalised"
	);

	let mut Expected = vec![b'a'; Span];

	Expected.extend_from_slice(b"\0\n");

	assert_eq!(
		std::fs::read(&Deep).expect("the deep fixture is read"),
		Expected
	);

	let _ = std::fs::remove_dir_all(&Root);
}
