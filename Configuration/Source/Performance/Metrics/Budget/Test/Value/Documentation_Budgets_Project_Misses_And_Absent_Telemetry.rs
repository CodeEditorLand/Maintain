//! # Performance::Metrics::Budget::Test::Value::Documentation_Budgets_Project_Misses_And_Absent_Telemetry: Documentation budgets project misses and absent telemetry.

/// Documentation budgets project misses and absent telemetry.
#[test]
fn Documentation_Budgets_Project_Misses_And_Absent_Telemetry() {
	let Empty = Build(&Sample::default());

	for ID in [
		"documentation.template-card-misses",
		"documentation.manual-page-misses",
		"documentation.coverage-matrix-misses",
		"documentation.publish-failures",
		"documentation.gc-runs",
		"documentation.gc-pruned",
		"documentation.publish-gc-pruned",
		"documentation.publish-repairs",
	] {
		assert_eq!(Value(&Empty, ID), None, "{ID}");
	}

	let Report = Build(&Sample {
		Documentation: Some(::PerformanceDocumentation::Row {
			Template_Card_Misses: 2,
			Manual_Page_Misses: 3,
			Coverage_Matrix_Fix_Misses: 1,
			Publish_Failures: 1,
			Documentation_Gc_Runs: 1,
			Documentation_Gc_Pruned: 2,
			Publish_Gc_Pruned: 3,
			Publish_Repairs: 4,
			..Default::default()
		}),

		..Default::default()
	});

	assert_eq!(
		Value(&Report, "documentation.template-card-misses"),
		Some(2)
	);

	assert_eq!(Value(&Report, "documentation.manual-page-misses"), Some(3));

	assert_eq!(
		Value(&Report, "documentation.coverage-matrix-misses"),
		Some(1)
	);

	assert_eq!(Value(&Report, "documentation.publish-failures"), Some(1));

	assert_eq!(Value(&Report, "documentation.gc-runs"), Some(1));

	assert_eq!(Value(&Report, "documentation.gc-pruned"), Some(2));

	assert_eq!(Value(&Report, "documentation.publish-gc-pruned"), Some(3));

	assert_eq!(Value(&Report, "documentation.publish-repairs"), Some(4));
}

use crate::Performance::Metrics::Budget::Value::Fn as Value;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
