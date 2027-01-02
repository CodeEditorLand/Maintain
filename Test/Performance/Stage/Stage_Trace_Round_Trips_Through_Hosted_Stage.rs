//! # Test::Performance::Stage::Stage_Trace_Round_Trips_Through_Hosted_Stage: stage trace JSONL round-trips and malformed lines are refused.

/// Stage trace JSONL round-trips and malformed lines are refused.
#[test]
fn Stage_Trace_Round_Trips_Through_Hosted_Stage() {
	let Record = Hosted::Stage::Record::From(
		"Maintain.Test",
		"Test.Owner",
		Hosted::Stage::Measured {
			Start_Millis: 1,
			End_Millis: 2,
			Wall_Millis: 1,
			CPU_Millis: Some(1),
			Peak_Memory_Bytes: Some(1024),
		},
		Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Cold,
		),
	);

	let Text = Hosted::Stage::Render_Trace(&[Record.clone()]);

	let Parsed = Hosted::Stage::Parse_Trace(&Text).expect("trace parses");

	assert_eq!(Parsed, vec![Record.clone()]);

	let Mixed = format!("warning: cargo diagnostic\n{Text}\n");

	assert_eq!(
		Hosted::Stage::Parse_Trace(&Mixed).expect("mixed trace parses"),
		vec![Record]
	);

	assert!(
		Hosted::Stage::Parse_Trace("not-json")
			.expect("diagnostic line ignored")
			.is_empty()
	);

	assert!(Hosted::Stage::Parse_Trace("{\"Stage\":").is_err());
}
