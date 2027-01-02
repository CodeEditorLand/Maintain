//! # Test::Validate::Selection::Shard::shard_mapping_reuses_store_shard_taxonomy: Shard mapping reuses store shard taxonomy.

/// Shard mapping reuses store shard taxonomy.
#[test]
fn shard_mapping_reuses_store_shard_taxonomy() {

	let Names = LibraryMaintain::Validate::Shard::Names();

	let Expected:Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.collect();

	assert_eq!(Names, Expected);

	assert!(Names.iter().any(|Each| Each == "Derived"));

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section(
			"Target/Knowledge.redb#Contract.Service"
		),

		vec!["Contract"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section(
			"Target/Knowledge.redb#Upstream.VSCodeProtocol"
		),

		vec!["Upstream"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section(
			"Target/Knowledge.redb#DerivedDecisionPolicy"
		),

		vec!["Derived"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section("Target/Knowledge.redb"),

		Names
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Contract/Service/Service.rs"
		),

		vec!["Contract"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Derived/Kind.rs"
		),

		vec!["Derived"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Cache/FactScan.rs"
		),

		vec!["Upstream"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Shard/All.rs"
		),

		Names
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Tabular/Source/Record/Descriptor.rs"
		),

		Names
	);

	assert!(
		LibraryMaintain::Validate::Shard::Of_Path("Element/Common/Source/X.ts")
			.is_empty()
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Normalize("Contract")
			.expect("known shard"),

		"Contract"
	);

	let Unknown = LibraryMaintain::Validate::Shard::Normalize("Missing")
		.expect_err("unknown shard must be refused");

	assert!(Unknown.contains("unknown knowledge shard"), "{Unknown}");

	let Service =
		LibraryMaintain::Validate::Shard::Of_Validator("service-graph");

	assert!(Service.iter().any(|Each| Each == "Contract"), "{Service:?}");

	let Fact_Keys = LibraryMaintain::Validate::Shard::Of_Validator("fact-keys");

	assert!(Fact_Keys.iter().any(|Each| Each == "Upstream"), "{Fact_Keys:?}");

	assert!(Fact_Keys.iter().any(|Each| Each == "Contract"), "{Fact_Keys:?}");

	let Mountain = LibraryMaintain::Validate::Shard::Of_Gate(
		"MountainSourceGeneratedCheck",
	);

	assert!(Mountain.iter().any(|Each| Each == "Upstream"), "{Mountain:?}");

	let Implementation =
		LibraryMaintain::Validate::Shard::Of_Gate("ImplementationStateCheck");

	assert!(
		Implementation.iter().any(|Each| Each == "Derived"),

		"{Implementation:?}"
	);

	assert!(
		LibraryMaintain::Validate::Shard::Of_Validator("defines").is_empty()
	);
}

use crate::Support::Selection::Names::Fn as Names;
