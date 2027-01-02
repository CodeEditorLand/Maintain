//! # Test::Substitute::Render::lower_renders_a_provider_impl_for_a_trait_contract: assert `lower` renders a provider struct and trait impl with `todo!()` methods for a trait contract

/// Assert `lower` renders a provider struct and trait impl with `todo!()`
/// methods for a trait contract.
#[test]
fn Lower_Renders_A_Provider_Impl_For_A_Trait_Contract() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"maintain-substitute-lower-trait",
		"tree",
	);

	std::fs::create_dir_all(Root.join("Target/Substitute"))
		.expect("scratch directory");

	std::fs::write(
		Root.join("Target/Substitute/Contract.rs"),
		"// generated\n\npub trait ILoggerService {\n	fn \
	                createLogger(&self); // createLogger(...)\n	fn \
	                getLogger(&self); // getLogger(...)\n}\n",
	)
	.expect("writes contract");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Root = Root.clone();

	let Handler =
		Substitute::Pipeline::Handler_For::Fn("lower").expect("lower handler");

	let Outcome = Handler(&Fixture).expect("renders the provider");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Provider.rs"))
			.expect("writes provider");

	assert!(Written.contains("pub struct ILoggerServiceProvider;"));

	assert!(
		Written.contains("impl ILoggerService for ILoggerServiceProvider {")
	);

	assert!(Written.contains("fn createLogger(&self)"));

	assert!(Written.contains("todo!(\"ILoggerService::createLogger\")"));

	assert!(Written.contains("fn getLogger(&self)"));

	assert!(Written.contains("todo!(\"ILoggerService::getLogger\")"));

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of::Fn(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Build::Driver::Substitute;
