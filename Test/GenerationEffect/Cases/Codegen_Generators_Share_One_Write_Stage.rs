//! # Test::GenerationEffect::Cases::Codegen_Generators_Share_One_Write_Stage: Every Codegen generator routes writes and comparisons through one stage.

/// Every Codegen generator routes writes and comparisons through one stage.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Codegen/Source");

	for Name in [
		"Engine/Contract/Fn.rs",
		"Derivation/DTO.rs",
		"Generator/DirectoryFence/Fn.rs",
		"Generator/Identity/Fn.rs",
		"Generator/LanguageFeatureSurface/Fn.rs",
		"Generator/PathLayout.rs",
		"Generator/Protocol/Fn.rs",
		"Generator/Reverse/Fn.rs",
		"Generator/Services/Run.rs",
		"Generator/Surface/Fn.rs",
		"Product/Merge/Fn.rs",
		"Sync/Run/Fn.rs",
		"Output/Tier/Fn.rs",
		"Output/Transport/Fn.rs",
	] {
		let At = Root.join(Name);

		let Text = std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()));

		assert!(
			Text.contains("Emit::Write")
				|| Text.contains("Emit::Apply")
				|| Text.contains("Emit::Skip")
				|| Text.contains("Eliminated::Fn"),
			"{Name} does not write or form through the shared Generator::Codegen::Engine stage"
		);
	}

	for Entry in walkdir::WalkDir::new(&Root) {
		let Entry = Entry.expect("walk Codegen sources");

		if !Entry.file_type().is_file() {
			continue;
		}

		let At = Entry.path();

		if At.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Name = At
			.strip_prefix(&Root)
			.expect("Codegen path")
			.to_string_lossy()
			.replace('\\', "/");

		if Name.ends_with("/Tests.rs")
			|| Name == "Tests.rs"
			|| Name.contains("/Tests/")
		{
			continue;
		}

		let Text = std::fs::read_to_string(At)
			.unwrap_or_else(|Cause| panic!("{Name}: {Cause}"));

		// Doc comments name the shared owners without calling them.
		let Code = Text
			.lines()
			.filter(|Line| !Line.trim_start().starts_with("//"))
			.collect::<Vec<_>>()
			.join("\n");

		for Forbidden in [
			"Table::Differs",
			"Table::Write",
			"Hosted::File::WriteChanged",
			"WriteChangedBytes",
		] {
			assert!(
				!Code.contains(Forbidden),
				"{Name} still calls {Forbidden}; use Generator::Codegen::Engine::Emit"
			);
		}

		if Name == "Generator/Reverse/Fn.rs" {
			assert_eq!(
				Code.matches("std::fs::write").count(),
				1,
				"Reverse writes only the authored ReversePolicy section directly"
			);
		} else {
			assert!(
				!Code.contains("std::fs::write"),
				"{Name} writes a file outside the Generator::Codegen::Engine::Emit stage"
			);
		}
	}
}

use std::path::PathBuf;
