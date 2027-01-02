//! # Test::Validate::Selection::Shard::test_shard_groups_suites_by_canonical_shard_order: Test shard groups suites by canonical shard order.

/// Test shard groups suites by canonical shard order.
#[test]
fn test_shard_groups_suites_by_canonical_shard_order() {
	use LibraryMaintain::Test::{Impact, Shard as Test_Shard};

	let Suite = |Name: &str, Path: &str| {
		Impact::Suite {
			Kind: Impact::Kind::Rust,

			Name: Name.to_string(),

			Path: Path.to_string(),

			Package: String::from("Substrate/Store"),

			Package_Name: String::from("LibraryStore"),

			Target: String::new(),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		}
	};

	let Plan = Impact::Plan {
		Mode: Impact::Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: vec![
			Suite("unsharded", "Element/Maintain/Test/Validate.rs"),
			Suite("upstream", "Substrate/Store/Source/Upstream/FactScan.rs"),
			Suite(
				"contract",
				"Substrate/Store/Source/Contract/Service/Service.rs",
			),
		],

		Impact: Default::default(),

		Notes: Vec::new(),
	};

	let Groups = Test_Shard::Groups(&Plan);

	let Keys: Vec<String> =
		Groups.iter().map(|(Shard, _)| Shard.clone()).collect();

	assert_eq!(Keys, vec!["Contract", "Upstream", String::new()]);

	assert_eq!(Groups[0].1.len(), 1);

	assert_eq!(Groups[0].1[0].Name, "contract");

	assert_eq!(Groups[1].1[0].Name, "upstream");

	assert_eq!(Groups[2].1[0].Name, "unsharded");
}
