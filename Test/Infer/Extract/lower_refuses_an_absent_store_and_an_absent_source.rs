//! # Test::Infer::Extract::lower_refuses_an_absent_store_and_an_absent_source: assert the `lower` handler refuses an absent store, then an absent source module after the store exists

/// Assert the `lower` handler refuses an absent store, then an absent source
/// module after the store exists.
#[test]
fn Lower_Refuses_An_Absent_Store_And_An_Absent_Source() {
	let Root = TestSupport::Scratch::Dir::Fn("maintain-infer-lower", "tree");

	let Knowledge = Root.join("Knowledge.redb");

	let Handler =
		Infer::Pipeline::Handler_For::Fn("lower").expect("lower handler");

	let Fixture = Infer::Contract::Context::ContractContextRowType {
		Environment: Vec::new(),

		Knowledge: Knowledge.clone(),

		Profile: String::from("Infer"),

		Rest: String::from("Rest"),

		Root: Root.clone(),
	};

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the store is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("store absent"),
		"the refusal names the absent store, got: {Cause}"
	);

	Store::Interface::Host::Write(
		&Knowledge,
		&Store::Interface::Host::Defaults(),
	)
	.expect("creates the store");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the source module is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("derive Editor plan"),
		"the refusal names the derive cause, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Build::Driver::Infer;
