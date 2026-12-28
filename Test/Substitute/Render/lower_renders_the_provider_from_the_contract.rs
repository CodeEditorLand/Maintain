//! # Test::Substitute::Render::lower_renders_the_provider_from_the_contract: Assert `lower` refuses an absent contract and renders an impl with

/// Assert `lower` refuses an absent contract and renders an impl with
/// `todo!()` methods from a contract file.
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-lower-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Target/Substitute"))
		.expect("scratch directory");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Root = Root.clone();

	let Handler =
		Substitute::Pipeline::Handler_For::Fn("lower").expect("lower handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the contract file is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("contract file is absent"),

		"the refusal names the absent contract, got: {Cause}"
	);

	std::fs::write(
		Root.join("Target/Substitute/Contract.rs"),

		"// generated\n\npub struct Position {\n	pub lineNumber: \
		                u32,\n}\n// operation Position::with\n// operation \
		                Position::delta\n/// operation Position::origin\n",
	)
	.expect("writes the contract");

	let Outcome = Handler(&Fixture).expect("renders the provider");

	assert_eq!(Outcome.Command, "Lower::Provider");

	assert_eq!(Outcome.Gate, "contract present");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Provider.rs"))
			.expect("writes the provider");

	assert!(Written.contains("impl Position {"));

	assert!(Written.contains("pub fn with(&self)"));

	assert!(Written.contains("todo!(\"Position::with\")"));

	assert!(Written.contains("pub fn delta(&self)"));

	assert!(Written.contains("pub fn origin(&self)"));

	assert!(Written.contains("todo!(\"Position::origin\")"));

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of::Fn(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
