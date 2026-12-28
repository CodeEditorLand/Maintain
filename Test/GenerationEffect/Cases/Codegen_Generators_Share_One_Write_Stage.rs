//! # Test::GenerationEffect::Cases::Codegen_Generators_Share_One_Write_Stage: Every Codegen generator routes writes and comparisons through one stage.

/// Every Codegen generator routes writes and comparisons through one stage.
#[test]
fn Fn() {

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration/Source/Codegen");

	for Name in [
		"Engine/Contract.rs",

		"Generator/DTO.rs",

		"Generator/DirectoryFence.rs",

		"Generator/Identity.rs",

		"Product/Merge.rs",

		"Generator/Reverse.rs",

		"Generator/Services.rs",

		"Generator/SwallowRules.rs",

		"Sync/Run.rs",

		"Output/Tier.rs",

		"Output/Transport.rs",
	] {
		let At = Root.join(Name);

		let Text = std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()));

		assert!(
			Text.contains("Emit::Write") || Text.contains("Emit::Apply"),

			"{Name} does not write through Codegen::Engine::Emit"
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

		// The interpreter and its stage are the one write path; every other
		// generator must call them instead of touching files itself.
		if Name == "Engine/Emit.rs" || Name == "Output/Eliminated.rs" {
			continue;
		}

		let Text = std::fs::read_to_string(At)
			.unwrap_or_else(|Cause| panic!("{Name}: {Cause}"));

		for Forbidden in [
			"Table::Differs",

			"Table::Write",

			"Hosted::File::WriteChanged",

			"WriteChangedBytes",
		] {
			assert!(
				!Text.contains(Forbidden),

				"{Name} still calls {Forbidden}; use Codegen::Engine::Emit"
			);
		}

		if Name == "Generator/Reverse/Fn.rs" {
			assert_eq!(
				Text.matches("std::fs::write").count(),

				1,

				"Reverse writes only the authored ReversePolicy section directly"
			);
		} else {
			assert!(
				!Text.contains("std::fs::write"),

				"{Name} writes a file outside the Codegen::Engine::Emit stage"
			);
		}
	}
}

use std::path::PathBuf;
