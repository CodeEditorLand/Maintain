//! # Performance::Metrics::Test::Render::Render_JSON_And_JSONL_Are_Deterministic: Render::JSON::Fn and Render::JSONL::Fn are deterministic and carry canonical keys.

/// Render::JSON::Fn and Render::JSONL::Fn are deterministic and carry canonical keys.
#[test]
fn Render_JSON_And_JSONL_Are_Deterministic() {
	let Report = Build(&Sample {
		Stages: vec![Record(
			"Maintain.Package.Copy",
			"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
			Hosted::Stage::Cache_Status::Hit,
			Hosted::Stage::Why_Rebuilt::Current,
			4,
		)],

		..Default::default()
	});

	let JSON = Render_JSON(&Report);

	assert!(JSON.ends_with('\n'));

	assert!(JSON.contains("\"Schema\": \"land.performance.metrics/1\""));

	let Lines = Render_JSONL(&Report);

	let Lines: Vec<&str> = Lines.lines().collect();

	assert!(Lines.iter().any(|Each| Each.contains("\"kind\":\"stage\"")));

	assert!(Lines.iter().any(|Each| Each.contains("\"kind\":\"why\"")));

	assert!(Lines.iter().any(|Each| Each.contains("\"kind\":\"fanout\"")));

	assert_eq!(Render_JSONL(&Report), Render_JSONL(&Report));
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSON::Fn as Render_JSON;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Report::Schema::Const as Schema;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
