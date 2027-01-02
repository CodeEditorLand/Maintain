//! # Test::Validate::Validator::Provenance::provenance_generated_regen_commands_skip_empty_and_preserve_finding_order: Provenance generated regen commands skip empty and preserve finding order.

/// Provenance generated regen commands skip empty and preserve finding order.
#[test]
fn provenance_generated_regen_commands_skip_empty_and_preserve_finding_order() {
	use Check::Provenance::{Generated_Finding, Generated_Scan};

	let Scan = Generated_Scan {
		Scanned: 0,

		Findings: vec![
			Generated_Finding {
				Check: "generated-stale-path",

				Output: "Element/A.rs".to_string(),

				Regen: "cargo run -q -p Maintain -- Codegen DTO",

				Detail: String::new(),
			},
			Generated_Finding {
				Check: "generated-stale-path",

				Output: "Element/B.rs".to_string(),

				Regen: "",

				Detail: String::new(),
			},
			Generated_Finding {
				Check: "generated-stale-path",

				Output: "Element/C.rs".to_string(),

				Regen: "cargo run -q -p Maintain -- Codegen DTO",

				Detail: String::new(),
			},
			Generated_Finding {
				Check: "generated-stale-path",

				Output: "Element/D.rs".to_string(),

				Regen: "cargo run -q -p Maintain -- Ownership",

				Detail: String::new(),
			},
		],
	};

	assert_eq!(
		Scan.Regen_Commands(),
		vec![
			"cargo run -q -p Maintain -- Codegen DTO",
			"cargo run -q -p Maintain -- Ownership",
		],
		"{Scan:?}"
	);

	assert!(Generated_Scan::default().Regen_Commands().is_empty());

	assert_eq!(
		Scan.Regen_Summary().as_deref(),
		Some(
			"cargo run -q -p Maintain -- Codegen DTO; cargo run -q -p Maintain -- Ownership"
		),
		"{Scan:?}"
	);

	assert!(Generated_Scan::default().Regen_Summary().is_none());
}

use LibraryMaintain::Validate::Check;
