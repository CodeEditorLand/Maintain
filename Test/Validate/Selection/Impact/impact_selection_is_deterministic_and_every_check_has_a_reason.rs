//! # Test::Validate::Selection::Impact::impact_selection_is_deterministic_and_every_check_has_a_reason: Impact selection is deterministic and every check has a reason.

/// Impact selection is deterministic and every check has a reason.
#[test]
fn impact_selection_is_deterministic_and_every_check_has_a_reason() {

	let First = Impact(&[
		"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",

		"Element/Mountain/tauri.conf.json",
	]);

	let Second = Impact(&[
		"Element/Mountain/tauri.conf.json",

		"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
	]);

	assert_eq!(First.To_JSON(), Second.To_JSON());

	assert_eq!(First.Changed, Second.Changed);

	assert!(First.Changed.windows(2).all(|Pair| Pair[0] <= Pair[1]));

	let Registry_Order:Vec<String> = LibraryMaintain::Registry::Validators::Fn()
		.iter()
		.map(|Each| Each.Name.to_string())
		.collect();

	let Selected_Order:Vec<String> = Names(&First.Validators);

	let Filtered:Vec<String> = Registry_Order
		.into_iter()
		.filter(|Each| Selected_Order.iter().any(|Name| Name == Each))
		.collect();

	assert_eq!(Selected_Order, Filtered);

	for List in [
		&First.Rows,

		&First.Generators,

		&First.Validators,

		&First.Gates,

		&First.Unit_Tests,

		&First.Vitest_Tests,

		&First.Scenarios,

		&First.Probes,
	] {
		for Each in List {
			assert!(
				!Each.Reasons.is_empty(),

				"selected check {} has no reason",

				Each.Name
			);
		}
	}
}

use crate::Support::Selection::Impact::Fn as Impact;
use crate::Support::Selection::Names::Fn as Names;
