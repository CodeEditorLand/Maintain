//! # Test::Performance::Gate::Gate_Validates_Catalog_And_Fails_Only_On_Regression: missing recorded reports pass, malformed reports fail and recorded regressions fail.

/// Missing recorded reports pass, malformed reports fail and recorded regressions fail.
#[test]
fn Gate_Validates_Catalog_And_Fails_Only_On_Regression() {
	let Root = Temporary("gate");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_ok());

	let Baseline = Hosted::Stage::Budget::Report::New(
		vec![Hosted::Stage::Budget::Sample {
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![100, 100, 100],

			Source: String::from("baseline"),
		}],
		Vec::new(),
		Vec::new(),
	);

	::PerformanceCore::Store::Write(
		&Root,
		::PerformanceCore::Contract::Baseline_Name,
		&Baseline,
	)
	.expect("write baseline");

	let Within = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![105, 105, 105],

			Source: String::from("current"),
		}],
		Vec::new(),
	);

	::PerformanceCore::Store::Write(
		&Root,
		::PerformanceCore::Contract::Report_Name,
		&Within,
	)
	.expect("write within report");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_ok());

	let Regressed = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![130, 130, 130],

			Source: String::from("current"),
		}],
		Vec::new(),
	);

	::PerformanceCore::Store::Write(
		&Root,
		::PerformanceCore::Contract::Report_Name,
		&Regressed,
	)
	.expect("write regressed report");

	let Error = LibraryMaintain::Performance::Gate::Check(&Root)
		.expect_err("regression fails gate");

	assert!(Error.contains("build.warm"));

	let Manager = ::PerformanceCore::Store::Manager(&Root);

	let Key =
		::PerformanceCore::Store::Key(::PerformanceCore::Contract::Report_Name)
			.expect("report key");

	let Entry_Path = Manager.Root().join(Key.Relative_Path());

	Hosted::File::Writes::WriteAtomic::Fn(&Entry_Path, "{broken")
		.expect("write corrupt report");

	assert!(LibraryMaintain::Performance::Gate::Check(&Root).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
