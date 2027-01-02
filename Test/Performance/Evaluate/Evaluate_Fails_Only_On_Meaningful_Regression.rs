//! # Test::Performance::Evaluate::Evaluate_Fails_Only_On_Meaningful_Regression: within, improved and insufficient-sample rows pass, a regression beyond the tolerance fails naming the benchmark and ratio, and zero baselines are incomparable.

/// Within, improved and insufficient-sample rows pass, a regression beyond the tolerance fails naming the benchmark and ratio, and zero baselines are incomparable.
#[test]
fn Evaluate_Fails_Only_On_Meaningful_Regression() {
	use bbtree::unsync::BBTreeMap;

	let Rows = ::PerformanceCore::Catalog::Rows();

	let mut Baseline = BBTreeMap::new();

	Baseline.insert(String::from("build.warm"), vec![100, 100, 100]);

	let mut Within = BBTreeMap::new();

	Within.insert(String::from("build.warm"), vec![105, 106, 107]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Within,
			&BBTreeMap::new(),
		),
	);

	assert!(::PerformanceCore::Evaluate::Check(&Report).is_ok());

	let mut Short = BBTreeMap::new();

	Short.insert(String::from("build.warm"), vec![500, 500]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Short,
			&BBTreeMap::new(),
		),
	);

	assert!(::PerformanceCore::Evaluate::Check(&Report).is_ok());

	let mut Regressed = BBTreeMap::new();

	Regressed.insert(String::from("build.warm"), vec![130, 130, 130]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Baseline,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BBTreeMap::new(),
		),
	);

	let Error = ::PerformanceCore::Evaluate::Check(&Report)
		.expect_err("regression fails");

	assert!(Error.contains("build.warm"));

	assert!(Error.contains("13000bp"));

	let mut Zero = BBTreeMap::new();

	Zero.insert(String::from("build.warm"), vec![0, 0, 0]);

	let Report = ::PerformanceCore::Evaluate::Build_Report(
		Rows,
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Zero,
			&BBTreeMap::new(),
		),
		::PerformanceCore::Evaluate::Build_Samples(
			Rows,
			&Regressed,
			&BBTreeMap::new(),
		),
	);

	assert!(::PerformanceCore::Evaluate::Check(&Report).is_ok());
}
