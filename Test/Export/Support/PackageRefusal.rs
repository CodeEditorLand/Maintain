//! # Test::Export::Support::PackageRefusal: Runs the `package` handler with one distribution configuration and returns the refusal the verification produces.

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;

/// Runs the `package` handler with one distribution configuration and returns
/// the refusal the verification produces.
pub(crate) fn Fn(
	Binary:LibraryMaintain::Configuration::Binary::Struct,
) -> String {
	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Root = std::env::temp_dir()
		.join(format!("maintain-export-distribution-{}", std::process::id()));

	Fixture.Config.Binary = Some(Binary);

	let Handler = Handler_For("package").expect("package handler");

	match Handler(&Fixture) {
		Ok(_) => panic!("the distribution setting must be refused"),

		Err(Cause) => Cause,
	}
}
