//! # Test::Validate::Validator::Behavior::build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads: Build environment read ratchet flags unallowlisted and accepts owner reads.

/// Build environment read ratchet flags unallowlisted and accepts owner reads.
#[test]
fn build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads()

{

	use LibraryMaintain::Gate::Check::Surface::Build_Environment_Read_Check::Check;

	let Fixture = Scratch("build-env-read-ratchet");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Read.rs",

		"pub fn Read() -> Option<String> {\n\tstd::env::var(\"ProductFlavor\").ok()\n}\n",
	);

	let Findings = Check(&Fixture);

	assert!(
		Findings.iter().any(|Each| {
			Each.contains(
				"unallowlisted runtime read of build/profile env `ProductFlavor`",
			) && Each.contains("Element/Sample/Source/Read.rs")
		}),

		"{Findings:?}"
	);

	let Routed = Scratch("build-env-read-ratchet-routed");

	Write_Fixture(
		&Routed,

		"Element/Sample/Source/Read.rs",

		"pub fn Read() -> Option<String> {\n\tHosted::Environment::Read::String(\"ProductFlavor\")\n}\n",
	);

	let Routed_Findings = Check(&Routed);

	assert!(Routed_Findings.is_empty(), "{Routed_Findings:?}");

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Routed);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
