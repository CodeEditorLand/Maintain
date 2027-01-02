//! # Test::GenerationEffect::Cases::Codegen_Generators_Share_One_Write_Stage: Every Codegen generator routes writes and comparisons through one stage.

/// Every Codegen generator routes writes and comparisons through one stage.
#[test]
fn Codegen_Generators_Share_One_Write_Stage() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	for Name in [
		"CodegenEngine/Source/Engine/Contract/Fn.rs",
		"CodegenDTO/Source/Derivation/DTO.rs",
		"CodegenDirectoryFence/Source/DirectoryFence/Fn.rs",
		"CodegenIdentity/Source/Identity/Fn.rs",
		"CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Fn.rs",
		"CodegenPathLayout/Source/PathLayout.rs",
		"CodegenProtocol/Source/Protocol/Fn.rs",
		"CodegenReverse/Source/Reverse/Fn.rs",
		"CodegenServices/Source/Services/Run.rs",
		"CodegenTransport/Source/Output/Transport/Fn.rs",
		"CodegenProduct/Source/Product/Merge/Fn.rs",
		"CodegenSync/Source/Sync/Run/Fn.rs",
		"CodegenTier/Source/Output/Tier/Fn.rs",
		"CodegenTransport/Source/Output/Transport/Fn.rs",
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

	for Crate in std::fs::read_dir(&Root).expect("read Maintain root") {
		let Crate = Crate.expect("Maintain entry");

		let Crate_Name = Crate.file_name().to_string_lossy().to_string();

		if !Crate_Name.starts_with("Codegen") || !Crate.path().is_dir() {
			continue;
		}

		let Source = Crate.path().join("Source");

		if !Source.is_dir() {
			continue;
		}

		for Entry in walkdir::WalkDir::new(&Source) {
			let Entry = Entry.expect("walk Codegen sources");

			if !Entry.file_type().is_file() {
				continue;
			}

			let At = Entry.path();

			if At.extension().and_then(|Each| Each.to_str()) != Some("rs") {
				continue;
			}

			let Name =
				Hosted::Path::Relative::Fn(&Root, At).expect("Codegen path");

			if Name.ends_with("/Tests.rs")
				|| Name == "Tests.rs"
				|| Name.contains("/Tests/")
			{
				continue;
			}

			let Text = std::fs::read_to_string(At)
				.unwrap_or_else(|Cause| panic!("{Name}: {Cause}"));

			// Inline test modules are not generator production code; they are
			// declared at file end.
			let Test_Module =
				Text.lines().enumerate().find_map(|(Index, Line)| {
					if Line.trim() != "#[cfg(test)]" {
						return None;
					}

					let Next = Text.lines().nth(Index + 1).unwrap_or("");

					Next.trim_start().starts_with("mod ").then_some(Index)
				});

			let Production = match Test_Module {
				Some(At) => {
					Text.lines().take(At).collect::<Vec<_>>().join("\n")
				},

				None => Text,
			};

			// Doc comments name the shared owners without calling them.
			let Code = Production
				.lines()
				.filter(|Line| !Line.trim_start().starts_with("//"))
				.collect::<Vec<_>>()
				.join("\n");

			for Forbidden in [
				"Table::Differs",
				"Table::Write",
				"Hosted::File::Writes::WriteChanged",
				"WriteChangedBytes",
			] {
				if Name == "CodegenOutput/Source/Output/Batch.rs"
					&& Forbidden == "Hosted::File::Writes::WriteChanged"
				{
					continue;
				}

				assert!(
					!Code.contains(Forbidden),
					"{Name} still calls {Forbidden}; use Generator::Codegen::Engine::Emit"
				);
			}

			if Name == "CodegenOutput/Source/Output/Batch.rs" {
				assert_eq!(
					Code.matches("Hosted::File::Writes::WriteChanged").count(),
					1,
					"Batch uses Hosted::File::Writes::WriteChanged only for the unstamped Verbatim path"
				);
			}

			if Name == "CodegenReverse/Source/Reverse/Fn.rs" {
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
}

use std::path::PathBuf;
