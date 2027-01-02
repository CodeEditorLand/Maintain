//! # Performance::Metrics::Budget::Test::Value::Missing_Telemetry_Is_Incomparable_Not_Regression: Missing telemetry is incomparable, never a regression.

/// Missing telemetry is incomparable, never a regression.
#[test]
fn Missing_Telemetry_Is_Incomparable_Not_Regression() {
	let Empty = Build(&Sample::default());

	assert_eq!(Value(&Empty, "cache.miss-basis-points"), None);

	assert_eq!(Value(&Empty, "fact.index-misses"), None);

	assert_eq!(Value(&Empty, "stage.miss-count"), None);

	assert!(Check(&Empty, &Empty).is_ok());

	assert!(
		Evaluate(&Empty, &Empty)
			.iter()
			.all(|Each| { Each.Evaluation.is_none() })
	);
}

use crate::Performance::Metrics::Budget::Check::Fn as Check;
use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Budget::Value::Fn as Value;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
