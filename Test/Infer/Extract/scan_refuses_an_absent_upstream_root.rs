//! # Test::Infer::Extract::scan_refuses_an_absent_upstream_root: Assert the `scan` handler refuses a root with no upstream checkout.

/// Assert the `scan` handler refuses a root with no upstream checkout.
#[test]
fn Scan_Refuses_An_Absent_Upstream_Root() {
	let Root = TestSupport::Scratch::Dir::Fn("maintain-infer-absent", "tree");

	let Fixture = Infer::Contract::Context::ContractContextRowType {
		Environment: Vec::new(),

		Knowledge: Root.join("Knowledge.redb"),

		Profile: String::from("Infer"),

		Rest: String::from("Rest"),

		Root: Root.clone(),
	};

	let Cause = match Infer::Pipeline::Handler_For::Fn("scan")
		.expect("scan handler")(&Fixture)
	{
		Ok(_) => panic!("the upstream root is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("upstream absent"),
		"the refusal names the absence, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Build::Driver::Infer;
