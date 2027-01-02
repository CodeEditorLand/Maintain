//! # Performance::Metrics::Budget::Test::Evaluate::CacheLayoutAndGcBudgetsDetectRelativeRegression: Cache layout and GC budgets detect a relative regression.

/// Cache layout and GC budgets detect a relative regression.
#[test]
fn CacheLayoutAndGcBudgetsDetectRelativeRegression() {
	let Baseline = Build(&Sample {
		Cache: Some(Hosted::Cache::Metrics::Snapshot {
			Pruned: 1,
			..Default::default()
		}),

		Cache_Layout: vec![crate::Performance::Metrics::Cache::Layout::Struct {
			Kind: String::from("stage-cache"),
			Entries: 1,
			Total_Bytes: 100,
			Collects: 1,
			..Default::default()
		}],

		..Default::default()
	});

	let Regressed = Build(&Sample {
		Cache: Some(Hosted::Cache::Metrics::Snapshot {
			Pruned: 10,
			..Default::default()
		}),

		Cache_Layout: vec![crate::Performance::Metrics::Cache::Layout::Struct {
			Kind: String::from("stage-cache"),
			Entries: 4,
			Total_Bytes: 300,
			Collects: 4,
			..Default::default()
		}],

		..Default::default()
	});

	let Error = Check(&Regressed, &Baseline).unwrap_err();

	for Expected in [
		"cache.gc-pruned",
		"cache.layout-bytes",
		"cache.layout-entries",
		"cache.layout-collects",
	] {
		assert!(
			Error.contains(Expected),
			"missing `{Expected}` in {Error}"
		);
	}

	let Results = Evaluate(&Regressed, &Baseline);

	for ID in [
		"cache.gc-pruned",
		"cache.layout-bytes",
		"cache.layout-entries",
		"cache.layout-collects",
	] {
		let Row = Results.iter().find(|Each| Each.ID == ID).expect("row");

		assert!(
			Row.Evaluation.as_ref().is_some_and(
				Hosted::Stage::Budget::Evaluation::Is_Regression
			),
			"{ID}: {Row:?}"
		);
	}
}

use crate::Performance::Metrics::Budget::Check::Fn as Check;
use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
