//! # Test::Performance::Stage::Report_Round_Trips_Through_Hosted_Stage_Budget: the structured report renders, parses and rejects a foreign schema.

/// The structured report renders, parses and rejects a foreign schema.
#[test]
fn Report_Round_Trips_Through_Hosted_Stage_Budget() {
	let Report = Hosted::Stage::Budget::Report::New(
		Vec::new(),
		vec![Hosted::Stage::Budget::Sample {
			Benchmark: String::from("build.warm"),

			Dimension: String::from("warm-build"),

			Unit: String::from("milliseconds"),

			Values: vec![10, 20, 30],

			Source: String::from("trace.jsonl"),
		}],
		Vec::new(),
	);

	let Text = Report.Render_JSON();

	let Parsed = Hosted::Stage::Budget::Report::Parse_JSON(&Text)
		.expect("report parses");

	assert_eq!(Parsed, Report);

	let Foreign = Text.replace("land.performance.report/1", "land.foreign/1");

	assert!(Hosted::Stage::Budget::Report::Parse_JSON(&Foreign).is_err());
}
