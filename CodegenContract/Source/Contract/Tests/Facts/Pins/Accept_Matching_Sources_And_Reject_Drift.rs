//! # Contract::Tests::Facts::Pins::Accept_Matching_Sources_And_Reject_Drift: matching pin sources pass and every drifted pin fails

/// Matching pin sources pass and every drifted pin fails.
#[test]
fn Pins_Accept_Matching_Sources_And_Reject_Drift() {
	let Root = Temp_Root::Fn("pins");

	let Types = Sample_Types::Fn();

	std::fs::write(Root.join("Upstream.ts"), Upstream_Sample::Const).unwrap();

	std::fs::write(Root.join("Mountain.rs"), Mountain_Sample::Const).unwrap();

	std::fs::write(Root.join("StorageDTO.rs"), Storage_Sample::Const).unwrap();

	let Rows = Facts::Check_Pins(&Root, &Types);

	assert_eq!(Rows.len(), 4);

	assert!(
		Rows.iter().all(|Each| Each.Level == "pass"),
		"expected all pins to pass: {Rows:?}"
	);

	// Drift: rename an upstream field, emit an unknown key and change a Rust
	// type.
	std::fs::write(
		Root.join("Upstream.ts"),
		Upstream_Sample::Const
			.replace("count?: number;", "providerId?: number;"),
	)
	.unwrap();

	std::fs::write(
		Root.join("Mountain.rs"),
		Mountain_Sample::Const
			.replace("\"count\": &Count,", "\"providerId\": &Provider,"),
	)
	.unwrap();

	std::fs::write(
		Root.join("StorageDTO.rs"),
		Storage_Sample::Const.replace("pub Key:String,", "pub Key:bool,"),
	)
	.unwrap();

	let Drifted = Facts::Check_Pins(&Root, &Types);

	assert_eq!(Drifted.len(), 4);

	let Failed: Vec<&str> = Drifted
		.iter()
		.filter(|Each| Each.Level == "error")
		.map(|Each| Each.Check.as_str())
		.collect();

	assert_eq!(Failed.len(), 4, "every drifted pin must fail: {Drifted:?}");

	TestSupport::Scratch::Clean::Fn(&Root);
}

use crate::Contract::{
	Facts,
	Tests::Support::{
		Mountain_Sample,
		Sample_Types,
		Storage_Sample,
		Temp_Root,
		Upstream_Sample,
	},
};
