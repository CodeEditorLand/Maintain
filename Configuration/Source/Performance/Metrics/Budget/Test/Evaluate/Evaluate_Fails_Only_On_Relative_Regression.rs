//! # Performance::Metrics::Budget::Test::Evaluate::Evaluate_Fails_Only_On_Relative_Regression: Evaluate fails only on a relative regression.

/// Evaluate fails only on a relative regression.
#[test]
fn Evaluate_Fails_Only_On_Relative_Regression() {
	let Baseline = Build(&Sample {
		Stages: vec![Gate(100, Hosted::Stage::Cache_Status::Miss)],

		..Default::default()
	});

	let Within = Build(&Sample {
		Stages: vec![Gate(110, Hosted::Stage::Cache_Status::Miss)],

		..Default::default()
	});

	let Regressed = Build(&Sample {
		Stages: vec![Gate(200, Hosted::Stage::Cache_Status::Miss)],

		..Default::default()
	});

	assert!(Check(&Within, &Baseline).is_ok());

	let Error = Check(&Regressed, &Baseline).unwrap_err();

	assert!(Error.contains("stage.rebuild-wall-millis"), "{Error}");

	let Results = Evaluate(&Regressed, &Baseline);

	let Row = Results
		.iter()
		.find(|Each| Each.ID == "stage.rebuild-wall-millis")
		.expect("row");

	assert_eq!(Row.Baseline, Some(100));

	assert_eq!(Row.Measured, Some(200));
}

use crate::Performance::Metrics::Budget::Check::Fn as Check;
use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Budget::Test::Gate::Fn as Gate;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
