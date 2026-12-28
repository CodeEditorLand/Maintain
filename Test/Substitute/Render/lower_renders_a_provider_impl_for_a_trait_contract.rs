//! # Test::Substitute::Render::lower_renders_a_provider_impl_for_a_trait_contract: Assert `lower` renders a provider struct and trait impl with `todo!()`

/// Assert `lower` renders a provider struct and trait impl with `todo!()`
/// methods for a trait contract.
#[test]
fn Fn() {

	let Root = std::env::temp_dir().join(format!(
		"maintain-substitute-lower-trait-{}",

		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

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

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
