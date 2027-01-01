//! # Test::Export::Support::PackageRefusal: Runs the `package` handler with one distribution configuration and returns the refusal the verification produces.

/// Runs the `package` handler with one distribution configuration and returns
/// the refusal the verification produces.
pub(crate) fn Fn(
	Binary: ::ConfigurationCore::Binary::ConfigurationCoreBinary,
) -> String {

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Root =
		TestSupport::Scratch::Dir::Fn("maintain-export-distribution", "tree");

	Fixture.Config.Binary = Some(Binary);

	match Handler_For("package").expect("package handler")(&Fixture) {
		Ok(_) => panic!("the distribution setting must be refused"),

		Err(Cause) => Cause,
	}
}

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
