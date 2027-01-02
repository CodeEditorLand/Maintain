//! # Test::Validate::Repository::read_json_and_write_json_round_trip_and_report_parse_errors: Read JSON and write JSON round trip and report parse errors.

/// Read JSON and write JSON round trip and report parse errors.
#[test]
fn read_json_and_write_json_round_trip_and_report_parse_errors() {

	let Root = TestSupport::Scratch::Dir::Fn("land-validate", "json");

	let Path = Root.join("Manifest.json");

	let Value = serde_json::json!({ "A": 1, "B": ["x"] });

	Repository::Write_JSON(&Path, &Value).expect("write json");

	assert_eq!(Repository::Read_JSON(&Path).expect("read json"), Value);

	std::fs::write(&Path, "{ not json").expect("write invalid");

	assert!(Repository::Read_JSON(&Path).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

use ::ValidateModel::Repository;
