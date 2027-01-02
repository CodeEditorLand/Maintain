//! # Test::Validate::Validator::Scan::whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners: Whole file read guard flags hash compare reads and accepts streaming owners.

/// Whole file read guard flags hash compare reads and accepts streaming owners.
#[test]
fn whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners() {

	use Check::Whole_File_Read::{Allowed, Run};

	let Dirty = Scratch("whole-file-read-dirty");

	let Paths:Vec<&str> = Allowed.iter().map(|(Path, _)| *Path).collect();

	let mut Unique = Paths.clone();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Unique.len(), Paths.len(), "allowlist paths are unique");

	assert!(
		Paths.windows(2).all(|Pair| Pair[0] < Pair[1]),

		"allowlist paths are sorted"
	);

	let Root = Root();

	for (Path, Reason) in Allowed {
		let Allowed_Text = std::fs::read_to_string(Root.join(*Path)).unwrap_or_default();

		assert!(
			Allowed_Text.contains("std::fs::read")
				|| Allowed_Text.contains("read_to_string")
				|| Allowed_Text.contains("read_to_end")
				|| Allowed_Text.contains("fs::read("),

			"{Path} is allowlisted but no whole-file read pattern remains"
		);

		assert!(
			Path.starts_with("Element/") || Path.starts_with("Substrate/"),

			"{Path}"
		);

		assert!(Path.ends_with(".rs"), "{Path}");

		assert!(!Path.contains('\\'), "{Path}");

		assert!(!Path.starts_with('/') && !Path.contains("//"), "{Path}");

		assert!(
			!Path.ends_with("/Tests.rs")
				&& !Path.ends_with("/tests.rs")
				&& !Path.ends_with("_Test.rs"),

			"{Path}"
		);

		for Segment in Path.split('/') {
			assert!(
				!matches!(
					Segment,

					"node_modules"
						| "Target"
						| "target"
						| ".git"
						| "dist"
						| "Generated"
						| "Documentation"
						| "coverage"
						| "Tests"
						| "tests"
				),

				"{Path} must not allowlist an unscanned directory"
			);
		}

		assert!(!Reason.is_empty(), "{Path} documents a reason");

		assert_eq!(
			Reason.trim(),

			*Reason,
			"{Path} reason has surrounding whitespace"
		);

		assert!(!Reason.contains('\n'), "{Path} reason is one line");
	}

	Write_Fixture(
		&Dirty,

		"Substrate/Hosted/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n\nfn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n\nfn Copy_It(From:&Path, To:&Path) {\n\tlet Bytes = std::fs::read(From).expect(\"read\");\n\n\tlet _ = Hosted::File::WriteChangedBytes::Fn(To, &Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Store/Source/Tests.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Cargo.toml",

		"[workspace]\nmembers = []\nexclude = [\"Element/Water\", \"Element/Maintain/Excluded\", \"Element/Maintain/Partial/Source\", \"Element/Maintain/Trailing/\"]\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/CodegenContract/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Spatial/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Mountain/Composition/Configuration/Source/Sample.rs",

		"fn Copy_It(From:&Path, To:&Path) {\n\tlet Bytes = std::fs::read(From).expect(\"read\");\n\n\tlet _ = Hosted::File::WriteChangedBytes::Fn(To, &Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Water/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Air/Configuration/Source/Sample.rs",

		"async fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = tokio::fs::read(Path).await.expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Store/Source/Tests/Helper.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/ServiceGraph/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/ValidateModel/Source/Sample.rs",

		"fn Copy_It(From:&Path, To:&Path) {\n\tlet Bytes = std::fs::read(From).expect(\"read\");\n\n\tlet _ = Hosted::File::WriteChangedBytes::Fn(To, &Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Deep/Leaf/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dual/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dual/Configuration/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Excluded/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Generated/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Test/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/Source/Sample_Test.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Spatial/Source/tests.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Echo/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Partial/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Partial/Configuration/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Target/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dual/Source/Scan.rs",

		"fn Scan_It(Path:&Path) -> usize {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tBytes.windows(2).count()\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Trailing/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Excluded/Configuration/Source/Sample.rs",

		"fn Excluded(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Tests/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Documentation/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	let Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Dirty.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-whole-file-hash-compare-reads")

				&& Each.contains("Substrate/Hosted/Source/Sample.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("hash/scan")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("compare:Existing")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("copy:Bytes")),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Tests.rs")),

		"unit-test files are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Substrate/Store/Source/Tests/Helper.rs")),

		"unit-test directories are outside the guard: {Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Air/Configuration/Source/Sample.rs")

				&& Each.contains("hash/scan")
		}),

		"tokio whole-file reads are scanned: {Errors:?}"
	);

	for Expected in [
		"Element/Maintain/CodegenContract/Source/Sample.rs",

		"Element/Maintain/Dependency/Source/Sample.rs",

		"Element/Maintain/ServiceGraph/Source/Sample.rs",

		"Element/Maintain/ValidateModel/Source/Sample.rs",

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Source/Sample.rs",

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Deep/Leaf/Source/Sample.rs",

		"Element/Maintain/Dual/Source/Sample.rs",

		"Element/Maintain/Dual/Configuration/Source/Sample.rs",

		"Element/Echo/Source/Sample.rs",

		"Element/Maintain/Partial/Configuration/Source/Sample.rs",

		"Substrate/Spatial/Source/Sample.rs",

		"Element/Mountain/Composition/Configuration/Source/Sample.rs",
	] {
		assert!(
			Errors.iter().any(|Each| Each.contains(Expected)),

			"newly governed Source root {Expected} is scanned: {Errors:?}"
		);
	}

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Water/Source/Sample.rs")),

		"workspace-excluded crates are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Excluded/Source/Sample.rs")),

		"nested workspace-excluded crates are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Excluded/Configuration/Source/Sample.rs")),

		"excluded parent Configuration/Source roots are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Trailing/Source/Sample.rs")),

		"trailing-slash workspace excludes are normalized: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Partial/Source/Sample.rs")),

		"workspace-excluded candidate Source roots are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Target/Source/Sample.rs")),

		"Target directories are outside root discovery: {Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Maintain/Dual/Source/Scan.rs")

				&& Each.contains("hash/scan")
		}),

		"token-scan whole-file reads are flagged: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Generated/Source/Sample.rs")),

		"generated directories are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Test/Source/Sample.rs")),

		"Test trees are outside root discovery: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Tests/Source/Sample.rs")),

		"Tests trees are outside root discovery: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Documentation/Source/Sample.rs")),

		"Documentation directories are outside root discovery: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Dependency/Source/Sample_Test.rs")),

		"_Test.rs files are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Substrate/Spatial/Source/tests.rs")),

		"tests.rs files are outside the guard: {Errors:?}"
	);

	let Clean = Scratch("whole-file-read-clean");

	Write_Fixture(
		&Clean,

		"Substrate/Hosted/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n\nfn Compare_It(Path:&Path, Text:&str) -> bool {\n\tHosted::File::Same::Fn(Path, Text.as_bytes())\n}\n\nfn Copy_It(From:&Path, To:&Path) {\n\tlet _ = Hosted::File::CopyChanged::Fn(From, To);\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Substrate/Hosted/Source/Cache/Object.rs",

		"fn Read_It(At:&Path) -> Option<String> {\n\tlet Bytes = std::fs::read(At).ok()?;\n\n\tSome(Hosted::Digest::Bytes::Fn(&Bytes))\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/CodegenContract/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Substrate/Spatial/Source/Clean.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tHosted::File::Same::Fn(Path, Text.as_bytes())\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Mountain/Composition/Configuration/Source/Clean.rs",

		"fn Copy_It(From:&Path, To:&Path) {\n\tlet _ = Hosted::File::CopyChanged::Fn(From, To);\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Format/Source/Rule/Markdown.rs",

		"fn Allowlisted(Path:&Path, Expected:&[u8]) -> bool {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tBytes == Expected\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Substrate/Store/Source/Decoder.rs",

		"fn Decode(Decoder:&mut impl std::io::Read) -> Vec<u8> {\n\tlet mut Buffer = Vec::new();\n\n\tDecoder.read_to_end(&mut Buffer).expect(\"read\");\n\n\tBuffer\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Common/Configuration/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/ValidateModel/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-whole-file-hash-compare-reads"
	}));

	TestSupport::Scratch::Clean::Fn(&Dirty);

	TestSupport::Scratch::Clean::Fn(&Clean);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Core::Root::Fn as Root;
use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
